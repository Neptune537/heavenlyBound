import 'package:flutter/material.dart';

enum DeviceFormFactor { ultrawideDesktop, standardDesktop, handheldConsole, tabletMobile }

class ResponsiveViewportWrapper extends StatelessWidget {
  final Widget child;

  const ResponsiveViewportWrapper({super.key, required this.child});

  static DeviceFormFactor getFormFactor(BuildContext context) {
    final size = MediaQuery.of(context).size;
    final aspect = size.width / size.height;

    if (aspect > 2.2) {
      return DeviceFormFactor.ultrawideDesktop;
    } else if (aspect >= 1.6) {
      return DeviceFormFactor.standardDesktop;
    } else if (aspect >= 1.4) {
      return DeviceFormFactor.handheldConsole;
    } else {
      return DeviceFormFactor.tabletMobile;
    }
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        return MediaQuery(
          data: MediaQuery.of(context),
          child: child,
        );
      },
    );
  }
}
