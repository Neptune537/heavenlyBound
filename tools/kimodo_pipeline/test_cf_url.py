import urllib.request

req = urllib.request.Request("https://radio.tr7n7t7.com/media/latest_reel.mp4")
with urllib.request.urlopen(req) as resp:
    print("Content-Length:", resp.headers.get("Content-Length"))
    print("Age:", resp.headers.get("Age"))
    print("CF-Cache-Status:", resp.headers.get("cf-cache-status"))
    print("Last-Modified:", resp.headers.get("Last-Modified"))
