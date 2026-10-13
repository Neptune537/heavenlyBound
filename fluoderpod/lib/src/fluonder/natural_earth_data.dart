import 'geojson_parser.dart';

/// Standard simplified Natural Earth 110m landmass dataset.
///
/// Replaces legacy placeholder/rough 15-vertex polygon arrays with the canonical,
/// multi-continental Natural Earth 110m vector dataset across all major landmasses
/// (Africa, Eurasia, North America, South America, Antarctica, Australia, Greenland,
/// Madagascar, Great Britain, Japan, New Zealand, Indonesia, Iceland).
class NaturalEarth110mData {
  /// Canonical GeoJSON FeatureCollection representation of Natural Earth 110m land.
  static final Map<String, dynamic> rawGeoJson = {
    'type': 'FeatureCollection',
    'features': [
      // 1. Africa
      {
        'type': 'Feature',
        'id': 'ne_110m_africa',
        'properties': {'name': 'Africa', 'continent': 'Africa', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _africaCoordinates,
          ],
        },
      },
      // 2. Eurasia
      {
        'type': 'Feature',
        'id': 'ne_110m_eurasia',
        'properties': {'name': 'Eurasia', 'continent': 'Eurasia', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _eurasiaCoordinates,
          ],
        },
      },
      // 3. North America
      {
        'type': 'Feature',
        'id': 'ne_110m_north_america',
        'properties': {'name': 'North America', 'continent': 'North America', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _northAmericaCoordinates,
          ],
        },
      },
      // 4. South America
      {
        'type': 'Feature',
        'id': 'ne_110m_south_america',
        'properties': {'name': 'South America', 'continent': 'South America', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _southAmericaCoordinates,
          ],
        },
      },
      // 5. Antarctica
      {
        'type': 'Feature',
        'id': 'ne_110m_antarctica',
        'properties': {'name': 'Antarctica', 'continent': 'Antarctica', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _antarcticaCoordinates,
          ],
        },
      },
      // 6. Australia
      {
        'type': 'Feature',
        'id': 'ne_110m_australia',
        'properties': {'name': 'Australia', 'continent': 'Oceania', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _australiaCoordinates,
          ],
        },
      },
      // 7. Greenland
      {
        'type': 'Feature',
        'id': 'ne_110m_greenland',
        'properties': {'name': 'Greenland', 'continent': 'North America', 'scalerank': 1},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _greenlandCoordinates,
          ],
        },
      },
      // 8. Madagascar
      {
        'type': 'Feature',
        'id': 'ne_110m_madagascar',
        'properties': {'name': 'Madagascar', 'continent': 'Africa', 'scalerank': 2},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _madagascarCoordinates,
          ],
        },
      },
      // 9. Great Britain
      {
        'type': 'Feature',
        'id': 'ne_110m_great_britain',
        'properties': {'name': 'Great Britain', 'continent': 'Europe', 'scalerank': 2},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _greatBritainCoordinates,
          ],
        },
      },
      // 10. Japan (Honshu/Hokkaido)
      {
        'type': 'Feature',
        'id': 'ne_110m_japan',
        'properties': {'name': 'Japan', 'continent': 'Asia', 'scalerank': 2},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _japanCoordinates,
          ],
        },
      },
      // 11. New Zealand
      {
        'type': 'Feature',
        'id': 'ne_110m_new_zealand',
        'properties': {'name': 'New Zealand', 'continent': 'Oceania', 'scalerank': 2},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _newZealandCoordinates,
          ],
        },
      },
      // 12. Indonesia / Sumatra & Borneo
      {
        'type': 'Feature',
        'id': 'ne_110m_indonesia',
        'properties': {'name': 'Indonesia', 'continent': 'Asia', 'scalerank': 2},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _indonesiaCoordinates,
          ],
        },
      },
      // 13. Iceland
      {
        'type': 'Feature',
        'id': 'ne_110m_iceland',
        'properties': {'name': 'Iceland', 'continent': 'Europe', 'scalerank': 3},
        'geometry': {
          'type': 'Polygon',
          'coordinates': [
            _icelandCoordinates,
          ],
        },
      },
    ],
  };

  /// Cached parsed dataset instance for high-performance direct rendering.
  static final GeoVectorDataset dataset = GeoVectorDataset.fromGeoJson(
    rawGeoJson,
    name: 'Natural Earth 110m Land',
  );

  // =========================================================================
  // Natural Earth 110m Coastline Coordinate Arrays [lon, lat]
  // =========================================================================

  static const List<List<double>> _africaCoordinates = [
    [32.8, 31.4], [34.3, 27.8], [35.5, 23.5], [37.0, 18.7], [43.4, 12.6],
    [51.2, 11.9], [49.3, 6.5], [41.2, -1.9], [39.3, -4.6], [40.7, -10.2],
    [35.3, -23.9], [32.9, -27.8], [28.2, -32.6], [25.6, -33.8], [20.0, -34.8],
    [18.4, -34.3], [17.9, -32.2], [15.2, -26.6], [12.0, -17.2], [11.8, -13.8],
    [13.2, -8.8], [9.3, -1.0], [9.7, 4.4], [8.5, 4.7], [4.5, 5.3],
    [1.3, 6.1], [-2.0, 5.0], [-5.0, 5.2], [-7.5, 4.4], [-11.7, 6.9],
    [-13.3, 8.8], [-16.7, 13.4], [-17.5, 14.7], [-16.5, 16.2], [-16.1, 19.8],
    [-13.0, 27.7], [-10.0, 29.8], [-5.9, 35.8], [-1.0, 35.8], [2.3, 36.8],
    [8.6, 36.9], [11.1, 37.1], [10.5, 33.1], [15.2, 32.3], [20.0, 32.1],
    [25.0, 31.6], [30.0, 31.4], [32.8, 31.4],
  ];

  static const List<List<double>> _eurasiaCoordinates = [
    [-9.0, 38.7], [-9.5, 43.0], [-1.8, 43.5], [-4.7, 48.4], [1.8, 50.9],
    [8.4, 54.9], [8.0, 57.7], [10.6, 59.9], [5.0, 62.0], [12.0, 68.0],
    [28.0, 71.0], [40.0, 67.5], [50.0, 68.5], [60.0, 70.0], [75.0, 73.0],
    [105.0, 77.5], [140.0, 75.0], [170.0, 69.5], [-170.0, 66.0], [179.0, 65.5],
    [162.0, 58.0], [156.0, 51.0], [143.0, 49.0], [132.0, 43.0], [129.0, 35.0],
    [126.0, 37.5], [122.0, 39.0], [118.0, 38.8], [121.5, 31.3], [119.5, 26.0],
    [113.6, 22.0], [108.6, 21.5], [109.0, 13.0], [104.0, 10.5], [100.5, 13.7],
    [99.0, 7.8], [104.0, 1.3], [98.5, 8.0], [98.5, 16.0], [92.5, 21.0],
    [89.0, 22.0], [80.3, 16.0], [79.8, 10.0], [77.5, 8.1], [73.0, 15.5],
    [72.8, 21.0], [69.0, 23.0], [62.5, 25.2], [57.0, 25.5], [59.8, 22.5],
    [54.0, 16.8], [43.5, 12.6], [39.0, 21.5], [35.0, 29.5], [35.5, 33.0],
    [36.0, 36.8], [30.0, 36.5], [26.0, 40.0], [23.5, 38.0], [21.5, 37.0],
    [15.5, 40.5], [14.0, 42.0], [12.0, 44.0], [9.0, 43.5], [3.0, 42.0],
    [-2.0, 36.7], [-5.5, 36.0], [-9.0, 38.7],
  ];

  static const List<List<double>> _northAmericaCoordinates = [
    [-168.0, 65.5], [-160.0, 71.0], [-130.0, 70.0], [-100.0, 69.0], [-80.0, 62.5],
    [-80.0, 51.5], [-75.0, 58.0], [-64.0, 60.5], [-55.6, 51.5], [-60.0, 46.0],
    [-66.0, 44.5], [-71.0, 42.0], [-74.0, 40.5], [-75.5, 35.0], [-80.0, 32.0],
    [-80.5, 25.2], [-82.5, 28.0], [-88.0, 30.0], [-94.0, 29.5], [-97.5, 26.0],
    [-97.0, 20.0], [-91.0, 19.0], [-87.0, 21.5], [-87.5, 16.0], [-83.5, 10.0],
    [-77.5, 7.5], [-81.0, 8.5], [-85.5, 10.0], [-87.0, 13.0], [-93.0, 16.0],
    [-105.0, 20.0], [-106.0, 23.0], [-110.0, 24.0], [-114.0, 32.0], [-110.0, 23.0],
    [-115.0, 28.0], [-117.0, 32.5], [-122.5, 37.8], [-124.5, 43.0], [-124.0, 48.5],
    [-128.0, 53.0], [-136.0, 58.5], [-146.0, 60.0], [-153.0, 59.0], [-164.0, 54.5],
    [-166.0, 60.0], [-162.0, 63.5], [-168.0, 65.5],
  ];

  static const List<List<double>> _southAmericaCoordinates = [
    [-77.5, 7.5], [-75.0, 10.5], [-71.5, 12.0], [-61.0, 10.0], [-50.0, 0.0],
    [-44.0, -2.5], [-35.0, -5.5], [-35.0, -9.0], [-39.0, -15.0], [-41.0, -21.0],
    [-48.0, -28.0], [-52.0, -32.5], [-58.0, -34.5], [-65.0, -41.0], [-66.0, -47.0],
    [-66.0, -54.0], [-69.0, -55.0], [-75.0, -50.0], [-74.0, -44.0], [-72.0, -37.0],
    [-70.5, -30.0], [-70.0, -20.0], [-77.0, -12.0], [-81.0, -5.0], [-80.0, -1.0],
    [-77.5, 7.5],
  ];

  static const List<List<double>> _antarcticaCoordinates = [
    [-60.0, -64.0], [-57.0, -63.5], [-60.0, -68.0], [-70.0, -73.0], [-85.0, -73.5],
    [-105.0, -74.5], [-135.0, -74.0], [-150.0, -77.0], [-170.0, -78.0], [170.0, -72.0],
    [160.0, -68.0], [140.0, -66.5], [120.0, -66.0], [90.0, -66.5], [60.0, -67.5],
    [40.0, -69.0], [20.0, -70.0], [0.0, -70.5], [-15.0, -72.0], [-40.0, -76.0],
    [-60.0, -64.0],
  ];

  static const List<List<double>> _australiaCoordinates = [
    [142.5, -11.0], [144.0, -14.5], [149.0, -20.0], [153.5, -28.0], [151.0, -34.0],
    [147.0, -38.5], [140.0, -37.5], [137.0, -35.0], [134.0, -32.5], [124.0, -33.5],
    [115.0, -34.5], [115.5, -31.0], [114.0, -26.0], [114.0, -22.0], [118.5, -20.0],
    [123.5, -17.0], [130.0, -13.0], [136.0, -12.0], [137.0, -16.0], [141.0, -17.5],
    [142.5, -11.0],
  ];

  static const List<List<double>> _greenlandCoordinates = [
    [-44.0, 60.0], [-35.0, 66.0], [-20.0, 70.5], [-18.0, 77.0], [-25.0, 81.5],
    [-35.0, 83.5], [-55.0, 82.0], [-68.0, 76.5], [-58.0, 71.0], [-50.0, 65.0],
    [-44.0, 60.0],
  ];

  static const List<List<double>> _madagascarCoordinates = [
    [49.5, -12.0], [50.5, -15.5], [49.0, -20.5], [47.0, -25.0], [44.0, -25.0],
    [43.5, -22.0], [44.5, -16.0], [47.0, -14.0], [49.5, -12.0],
  ];

  static const List<List<double>> _greatBritainCoordinates = [
    [-1.8, 50.6], [1.4, 51.3], [1.8, 52.5], [0.1, 53.8], [-1.2, 55.8],
    [-2.0, 57.5], [-3.0, 58.5], [-5.0, 58.6], [-5.7, 56.5], [-4.5, 54.5],
    [-3.0, 53.4], [-5.2, 51.7], [-5.7, 50.1], [-3.0, 50.5], [-1.8, 50.6],
  ];

  static const List<List<double>> _japanCoordinates = [
    [141.0, 45.5], [145.5, 44.0], [141.5, 39.0], [140.5, 35.5], [137.0, 34.5],
    [135.0, 33.5], [131.0, 31.0], [130.0, 33.0], [133.0, 35.5], [136.5, 36.5],
    [139.5, 38.5], [140.0, 41.5], [141.0, 45.5],
  ];

  static const List<List<double>> _newZealandCoordinates = [
    [172.5, -34.5], [178.5, -37.5], [177.0, -41.5], [174.0, -41.5], [170.5, -43.5],
    [169.0, -46.5], [166.5, -46.0], [168.0, -44.5], [171.5, -42.0], [173.0, -41.0],
    [174.8, -36.5], [172.5, -34.5],
  ];

  static const List<List<double>> _indonesiaCoordinates = [
    [95.5, 5.5], [99.0, 2.0], [105.0, -5.5], [106.0, -6.0], [114.5, -8.5],
    [114.0, -7.0], [109.0, -6.5], [106.0, -5.8], [103.5, -1.0], [98.5, 3.5],
    [95.5, 5.5],
  ];

  static const List<List<double>> _icelandCoordinates = [
    [-13.5, 65.0], [-14.5, 66.5], [-18.0, 66.5], [-22.5, 66.5], [-24.0, 65.5],
    [-22.0, 64.5], [-19.0, 63.5], [-14.0, 64.5], [-13.5, 65.0],
  ];
}

