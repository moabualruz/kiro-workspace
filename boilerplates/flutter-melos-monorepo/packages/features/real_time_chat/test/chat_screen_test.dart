import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/mockito.dart';
import 'package:real_time/real_time.dart';
import 'package:real_time_chat/real_time_chat.dart';

class MockWebSocketService extends Mock implements WebSocketService {}

void main() {
  group('ChatScreen', () {
    late MockWebSocketService mockWebSocketService;

    setUp(() {
      mockWebSocketService = MockWebSocketService();
      
      // Mock the streams
      when(mockWebSocketService.messageStream).thenAnswer(
        (_) => Stream.empty(),
      );
      when(mockWebSocketService.errorStream).thenAnswer(
        (_) => Stream.empty(),
      );
    });

    testWidgets('ChatScreen renders correctly', (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: ChatScreen(
            channelId: 'test-channel',
            userId: 'user-1',
            userName: 'Test User',
            webSocketService: mockWebSocketService,
          ),
        ),
      );

      expect(find.byType(ChatScreen), findsOneWidget);
      expect(find.byType(TextField), findsOneWidget);
      expect(find.byType(FloatingActionButton), findsOneWidget);
    });

    testWidgets('ChatScreen sends message on button press', (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: ChatScreen(
            channelId: 'test-channel',
            userId: 'user-1',
            userName: 'Test User',
            webSocketService: mockWebSocketService,
          ),
        ),
      );

      // Enter text
      await tester.enterText(find.byType(TextField), 'Hello World');
      await tester.pumpAndSettle();

      // Tap send button
      await tester.tap(find.byType(FloatingActionButton));
      await tester.pumpAndSettle();

      // Verify send was called
      verify(mockWebSocketService.send(any)).called(greaterThan(0));
    });

    testWidgets('ChatScreen displays messages', (WidgetTester tester) async {
      final messageController = StreamController<WebSocketMessage>();

      when(mockWebSocketService.messageStream).thenAnswer(
        (_) => messageController.stream,
      );
      when(mockWebSocketService.errorStream).thenAnswer(
        (_) => Stream.empty(),
      );

      await tester.pumpWidget(
        MaterialApp(
          home: ChatScreen(
            channelId: 'test-channel',
            userId: 'user-1',
            userName: 'Test User',
            webSocketService: mockWebSocketService,
          ),
        ),
      );

      // Emit a message
      messageController.add(
        WebSocketMessage(
          type: 'chat:message',
          data: {
            'id': 'msg-1',
            'userId': 'user-2',
            'userName': 'Other User',
            'content': 'Hello!',
            'timestamp': DateTime.now().toIso8601String(),
          },
        ),
      );

      await tester.pumpAndSettle();

      expect(find.text('Hello!'), findsOneWidget);
      expect(find.text('Other User'), findsOneWidget);

      await messageController.close();
    });

    testWidgets('ChatScreen handles errors', (WidgetTester tester) async {
      final errorController = StreamController<String>();

      when(mockWebSocketService.messageStream).thenAnswer(
        (_) => Stream.empty(),
      );
      when(mockWebSocketService.errorStream).thenAnswer(
        (_) => errorController.stream,
      );

      await tester.pumpWidget(
        MaterialApp(
          home: ChatScreen(
            channelId: 'test-channel',
            userId: 'user-1',
            userName: 'Test User',
            webSocketService: mockWebSocketService,
          ),
        ),
      );

      // Emit an error
      errorController.add('Connection failed');
      await tester.pumpAndSettle();

      expect(find.byType(SnackBar), findsOneWidget);
      expect(find.text('Error: Connection failed'), findsOneWidget);

      await errorController.close();
    });
  });
}

import 'dart:async';
