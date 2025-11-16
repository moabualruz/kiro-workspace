import 'package:flutter/material.dart';
import 'package:real_time/real_time.dart';

/// Chat message model
class ChatMessage {
  final String id;
  final String userId;
  final String userName;
  final String content;
  final DateTime timestamp;
  final bool isOwn;

  ChatMessage({
    required this.id,
    required this.userId,
    required this.userName,
    required this.content,
    required this.timestamp,
    required this.isOwn,
  });
}

/// Chat screen widget
class ChatScreen extends StatefulWidget {
  final String channelId;
  final String userId;
  final String userName;
  final WebSocketService webSocketService;

  const ChatScreen({
    Key? key,
    required this.channelId,
    required this.userId,
    required this.userName,
    required this.webSocketService,
  }) : super(key: key);

  @override
  State<ChatScreen> createState() => _ChatScreenState();
}

class _ChatScreenState extends State<ChatScreen> {
  final TextEditingController _messageController = TextEditingController();
  final List<ChatMessage> _messages = [];
  late WebSocketService _ws;

  @override
  void initState() {
    super.initState();
    _ws = widget.webSocketService;
    _setupWebSocket();
  }

  void _setupWebSocket() {
    // Subscribe to chat channel
    _ws.subscribe('chat:${widget.channelId}');

    // Listen for incoming messages
    _ws.messageStream.listen((message) {
      if (message.type == 'chat:message') {
        final data = message.data as Map<String, dynamic>;
        setState(() {
          _messages.add(ChatMessage(
            id: data['id'] as String,
            userId: data['userId'] as String,
            userName: data['userName'] as String,
            content: data['content'] as String,
            timestamp: DateTime.parse(data['timestamp'] as String),
            isOwn: data['userId'] == widget.userId,
          ));
        });
      }
    });

    // Listen for errors
    _ws.errorStream.listen((error) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Error: $error')),
      );
    });
  }

  void _sendMessage() {
    if (_messageController.text.isEmpty) return;

    final message = WebSocketMessage(
      type: 'chat:send',
      data: {
        'channelId': widget.channelId,
        'userId': widget.userId,
        'userName': widget.userName,
        'content': _messageController.text,
        'timestamp': DateTime.now().toIso8601String(),
      },
    );

    _ws.send(message);
    _messageController.clear();
  }

  @override
  void dispose() {
    _messageController.dispose();
    _ws.unsubscribe('chat:${widget.channelId}');
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text('Chat - ${widget.channelId}'),
      ),
      body: Column(
        children: [
          Expanded(
            child: ListView.builder(
              itemCount: _messages.length,
              itemBuilder: (context, index) {
                final msg = _messages[index];
                return _buildMessageBubble(msg);
              },
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(8.0),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _messageController,
                    decoration: InputDecoration(
                      hintText: 'Type a message...',
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(8),
                      ),
                    ),
                    onSubmitted: (_) => _sendMessage(),
                  ),
                ),
                const SizedBox(width: 8),
                FloatingActionButton(
                  onPressed: _sendMessage,
                  child: const Icon(Icons.send),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildMessageBubble(ChatMessage message) {
    return Align(
      alignment: message.isOwn ? Alignment.centerRight : Alignment.centerLeft,
      child: Container(
        margin: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        decoration: BoxDecoration(
          color: message.isOwn ? Colors.blue : Colors.grey[300],
          borderRadius: BorderRadius.circular(12),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            if (!message.isOwn)
              Text(
                message.userName,
                style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 12),
              ),
            Text(
              message.content,
              style: TextStyle(
                color: message.isOwn ? Colors.white : Colors.black,
              ),
            ),
            Text(
              _formatTime(message.timestamp),
              style: TextStyle(
                fontSize: 10,
                color: message.isOwn ? Colors.white70 : Colors.grey[600],
              ),
            ),
          ],
        ),
      ),
    );
  }

  String _formatTime(DateTime time) {
    return '${time.hour}:${time.minute.toString().padLeft(2, '0')}';
  }
}
