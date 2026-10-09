import 'package:flutter/material.dart';
import '../core/constants/app_constants.dart';

class CyberCard extends StatelessWidget {
  final Widget child;
  final EdgeInsetsGeometry? padding;
  final Color? borderColor;
  final double borderWidth;
  final double borderRadius;

  const CyberCard({
    super.key,
    required this.child,
    this.padding,
    this.borderColor,
    this.borderWidth = 1.0,
    this.borderRadius = 8.0,
  });

  @override
  Widget build(BuildContext context) {
    final borderCol = borderColor ?? AppConstants.cyanNeon.withValues(alpha: 0.4);

    return Container(
      padding: padding ?? const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: AppConstants.surfacePanel,
        borderRadius: BorderRadius.circular(borderRadius),
        border: Border.all(color: borderCol, width: borderWidth),
        boxShadow: [
          BoxShadow(
            color: borderCol.withValues(alpha: 0.12),
            blurRadius: 8,
            spreadRadius: 1,
          )
        ],
      ),
      child: child,
    );
  }
}

class CyberButton extends StatelessWidget {
  final String label;
  final IconData? icon;
  final VoidCallback? onPressed;
  final Color? color;
  final bool isSecondary;
  final bool isLoading;

  const CyberButton({
    super.key,
    required this.label,
    this.icon,
    this.onPressed,
    this.color,
    this.isSecondary = false,
    this.isLoading = false,
  });

  @override
  Widget build(BuildContext context) {
    final baseColor = color ?? AppConstants.cyanNeon;

    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: isLoading ? null : onPressed,
        borderRadius: BorderRadius.circular(4),
        splashColor: baseColor.withValues(alpha: 0.3),
        child: Ink(
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
          decoration: BoxDecoration(
            color: isSecondary ? baseColor.withValues(alpha: 0.1) : baseColor.withValues(alpha: 0.2),
            borderRadius: BorderRadius.circular(4),
            border: Border.all(color: baseColor, width: 1.2),
            boxShadow: [
              BoxShadow(
                color: baseColor.withValues(alpha: 0.25),
                blurRadius: 6,
              ),
            ],
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              if (isLoading)
                SizedBox(
                  width: 14,
                  height: 14,
                  child: CircularProgressIndicator(
                    strokeWidth: 2,
                    valueColor: AlwaysStoppedAnimation<Color>(baseColor),
                  ),
                )
              else if (icon != null) ...[
                Icon(icon, size: 16, color: baseColor),
                const SizedBox(width: 8),
              ],
              Text(
                label.toUpperCase(),
                style: TextStyle(
                  color: baseColor,
                  fontSize: 12,
                  fontWeight: FontWeight.w700,
                  letterSpacing: 1.2,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
