import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('Fluoder Reactivity Primitives Tool Tests', () {
    test('FluoderSignal reactive value updates and listener notification', () {
      final signal = FluoderSignal<int>(10);
      expect(signal.value, equals(10));

      final values = <int>[];
      void listener(int val) => values.add(val);

      signal.addListener(listener);

      signal.value = 20;
      signal.value = 30;
      // Assigning the same value should not trigger listeners
      signal.value = 30;

      expect(values, equals([20, 30]));

      signal.removeListener(listener);
      signal.value = 40;
      expect(values, equals([20, 30])); // No additional notification
    });

    test('FluoderStore key-value state and listener notifications', () {
      final store = FluoderStore();
      expect(store.get('sector'), isNull);

      int notifyCount = 0;
      void onNotify() => notifyCount++;

      store.addListener(onNotify);

      store.set('sector', 'SECTOR_07');
      expect(store.get('sector'), equals('SECTOR_07'));
      expect(notifyCount, equals(1));

      store.set('threatLevel', 5);
      expect(store.get('threatLevel'), equals(5));
      expect(notifyCount, equals(2));

      store.removeListener(onNotify);
      store.set('threatLevel', 1);
      expect(notifyCount, equals(2));
    });

    testWidgets('FluoderScope InheritedWidget propagates store through element tree', (tester) async {
      final store1 = FluoderStore()..set('theme', 'dark');
      final store2 = FluoderStore()..set('theme', 'light');

      FluoderStore? capturedStore;

      await tester.pumpWidget(
        FluoderScope(
          store: store1,
          child: Builder(
            builder: (context) {
              capturedStore = context.dependOnInheritedWidgetOfExactType<FluoderScope>()?.store;
              return Container();
            },
          ),
        ),
      );

      expect(capturedStore?.get('theme'), equals('dark'));

      await tester.pumpWidget(
        FluoderScope(
          store: store2,
          child: Builder(
            builder: (context) {
              capturedStore = context.dependOnInheritedWidgetOfExactType<FluoderScope>()?.store;
              return Container();
            },
          ),
        ),
      );

      expect(capturedStore?.get('theme'), equals('light'));
    });
  });
}
