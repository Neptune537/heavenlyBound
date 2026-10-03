class InputBitmasks {
  static const int forward = 1 << 0;
  static const int backward = 1 << 1;
  static const int left = 1 << 2;
  static const int right = 1 << 3;
  static const int jump = 1 << 4;
  static const int crouch = 1 << 5;
  static const int fire = 1 << 6;
  static const int aim = 1 << 7;
  static const int perspective = 1 << 8;
}

class InputPacketDart {
  int buttonBitmask;
  double mouseDeltaX;
  double mouseDeltaY;
  double analogMoveX;
  double analogMoveY;
  int timestampMs;

  InputPacketDart({
    this.buttonBitmask = 0,
    this.mouseDeltaX = 0.0,
    this.mouseDeltaY = 0.0,
    this.analogMoveX = 0.0,
    this.analogMoveY = 0.0,
    this.timestampMs = 0,
  });

  void setButton(int mask, bool isPressed) {
    if (isPressed) {
      buttonBitmask |= mask;
    } else {
      buttonBitmask &= ~mask;
    }
  }

  bool isPressed(int mask) => (buttonBitmask & mask) != 0;

  void resetDeltas() {
    mouseDeltaX = 0.0;
    mouseDeltaY = 0.0;
  }
}
