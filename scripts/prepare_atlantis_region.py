"""Prepare bounded, georeferenced USGS imagery and elevation for Atlantis."""
import concurrent.futures
import datetime
import io
import json
import math
from pathlib import Path
import urllib.parse
import urllib.request

from PIL import Image

ROOT = Path(__file__).resolve().parents[1] / "dist" / "assets" / "atlantis-region"
IMAGERY = "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer"
ELEVATION = "https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer"
LAT, LON = 29.614699, -95.19318


def read(url):
    request = urllib.request.Request(url, headers={"User-Agent": "AtlantisTerrainPreparation/1.0"})
    with urllib.request.urlopen(request, timeout=90) as response:
        return response.read()


def export(service, bounds, size, image_format, **extra):
    params = {
        "f": "image", "bbox": ",".join(map(str, bounds)), "bboxSR": 4326,
        "imageSR": 4326, "size": f"{size},{size}", "format": image_format,
        "adjustAspectRatio": "false", "interpolation": "RSP_BilinearInterpolation",
        **extra,
    }
    url = service + "/exportImage?" + urllib.parse.urlencode(params)
    return url, read(url)


def prepare(half_size):
    name = f"{half_size // 1000}km"
    latitude_span = math.degrees(half_size / 6_371_008.8)
    longitude_span = latitude_span / math.cos(math.radians(LAT))
    bounds = [LON - longitude_span, LAT - latitude_span, LON + longitude_span, LAT + latitude_span]
    image_url, image_bytes = export(IMAGERY, bounds, 2048, "jpg", bandIds="0,1,2", compressionQuality=92)
    image = Image.open(io.BytesIO(image_bytes)).convert("RGB")
    if image.size != (2048, 2048) or max(image.getextrema()[i][1] for i in range(3)) < 30:
        raise ValueError(f"Missing imagery for {name}")
    image.save(ROOT / f"{name}.jpg", quality=92, optimize=True)
    dem_url, dem_bytes = export(ELEVATION, bounds, 257, "tiff", pixelType="F32",
                                renderingRule=json.dumps({"rasterFunction": "None"}))
    dem = Image.open(io.BytesIO(dem_bytes))
    if dem.size != (257, 257) or dem.mode != "F":
        raise ValueError(f"Expected raw float DEM for {name}, got {dem.mode} {dem.size}")
    heights = list(dem.getdata())
    if any(not math.isfinite(value) or value < -100 or value > 1000 for value in heights):
        raise ValueError(f"Invalid DEM heights for {name}")
    dem_name = f"{name}-dem.json"
    (ROOT / dem_name).write_text(json.dumps({
        "bounds": bounds, "width": 257, "height": 257,
        "heights": [round(value, 3) for value in heights],
        "source": "USGS 3DEP bare-earth elevation",
    }, separators=(",", ":")), encoding="utf-8")
    print(f"Prepared {name}: {min(heights):.1f}..{max(heights):.1f} m", flush=True)
    return {"half_size_m": half_size, "bounds": bounds, "image": f"{name}.jpg",
            "dem": dem_name, "imagery_request": image_url, "elevation_request": dem_url}


def main():
    ROOT.mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        layers = list(pool.map(prepare, [2000, 8000, 32000]))
    manifest = {
        "anchor": {"lat": LAT, "lon": LON}, "layers": layers,
        "prepared_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "imagery_credit": "USGS, USDA, The National Map: Orthoimagery. January 09, 2025.",
        "imagery_service": IMAGERY, "elevation_service": ELEVATION,
        "note": "Aerial imagery and elevation snapshots. Acquisition dates vary by source tile.",
    }
    (ROOT / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
