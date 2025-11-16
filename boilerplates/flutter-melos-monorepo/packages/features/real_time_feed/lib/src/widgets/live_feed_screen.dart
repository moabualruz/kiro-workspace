import 'package:flutter/material.dart';
import 'package:real_time/real_time.dart';

/// Live feed item model
class LiveFeedItem {
  final String id;
  final String title;
  final String content;
  final DateTime timestamp;
  final String? imageUrl;
  final String? category;

  LiveFeedItem({
    required this.id,
    required this.title,
    required this.content,
    required this.timestamp,
    this.imageUrl,
    this.category,
  });
}

/// Live feed screen widget
class LiveFeedScreen extends StatefulWidget {
  final String feedId;
  final SSEService sseService;

  const LiveFeedScreen({
    Key? key,
    required this.feedId,
    required this.sseService,
  }) : super(key: key);

  @override
  State<LiveFeedScreen> createState() => _LiveFeedScreenState();
}

class _LiveFeedScreenState extends State<LiveFeedScreen> {
  late SSEService _sse;
  final List<LiveFeedItem> _feedItems = [];
  bool _isConnected = false;

  @override
  void initState() {
    super.initState();
    _sse = widget.sseService;
    _setupSSE();
  }

  void _setupSSE() {
    // Listen for connection state changes
    _sse.stateStream.listen((state) {
      setState(() {
        _isConnected = state == SSEState.connected;
      });

      if (state == SSEState.connected) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Connected to live feed')),
        );
      } else if (state == SSEState.reconnecting) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Reconnecting...')),
        );
      }
    });

    // Listen for incoming events
    _sse.eventStream.listen((event) {
      if (event.event == 'feed:update' || event.event.isEmpty) {
        try {
          final data = event.toJson();
          setState(() {
            _feedItems.insert(
              0,
              LiveFeedItem(
                id: data['id'] as String? ?? event.id,
                title: data['title'] as String? ?? 'Update',
                content: data['content'] as String? ?? event.data,
                timestamp: DateTime.now(),
                imageUrl: data['imageUrl'] as String?,
                category: data['category'] as String?,
              ),
            );
          });
        } catch (e) {
          logger.e('Failed to parse feed item: $e');
        }
      }
    });

    // Listen for errors
    _sse.errorStream.listen((error) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Error: $error')),
      );
    });

    // Connect to SSE
    _sse.connect();
  }

  @override
  void dispose() {
    _sse.disconnect();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Live Feed'),
        actions: [
          Padding(
            padding: const EdgeInsets.all(16.0),
            child: Center(
              child: _isConnected
                  ? const Tooltip(
                      message: 'Connected',
                      child: CircleAvatar(
                        radius: 6,
                        backgroundColor: Colors.green,
                      ),
                    )
                  : const Tooltip(
                      message: 'Disconnected',
                      child: CircleAvatar(
                        radius: 6,
                        backgroundColor: Colors.red,
                      ),
                    ),
            ),
          ),
        ],
      ),
      body: _feedItems.isEmpty
          ? Center(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  const Icon(Icons.feed, size: 64, color: Colors.grey),
                  const SizedBox(height: 16),
                  Text(
                    _isConnected ? 'Waiting for updates...' : 'Connecting...',
                    style: const TextStyle(color: Colors.grey),
                  ),
                ],
              ),
            )
          : RefreshIndicator(
              onRefresh: () async {
                _sse.disconnect();
                await Future.delayed(const Duration(seconds: 1));
                _sse.connect();
              },
              child: ListView.builder(
                itemCount: _feedItems.length,
                itemBuilder: (context, index) {
                  final item = _feedItems[index];
                  return _buildFeedItem(item);
                },
              ),
            ),
    );
  }

  Widget _buildFeedItem(LiveFeedItem item) {
    return Card(
      margin: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (item.imageUrl != null)
            Image.network(
              item.imageUrl!,
              height: 200,
              width: double.infinity,
              fit: BoxFit.cover,
              errorBuilder: (context, error, stackTrace) {
                return Container(
                  height: 200,
                  color: Colors.grey[300],
                  child: const Center(
                    child: Icon(Icons.image_not_supported),
                  ),
                );
              },
            ),
          Padding(
            padding: const EdgeInsets.all(12.0),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        item.title,
                        style: const TextStyle(
                          fontSize: 16,
                          fontWeight: FontWeight.bold,
                        ),
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    if (item.category != null)
                      Chip(
                        label: Text(item.category!),
                        visualDensity: VisualDensity.compact,
                      ),
                  ],
                ),
                const SizedBox(height: 8),
                Text(
                  item.content,
                  maxLines: 3,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: Colors.grey[700]),
                ),
                const SizedBox(height: 8),
                Text(
                  _formatTime(item.timestamp),
                  style: TextStyle(
                    fontSize: 12,
                    color: Colors.grey[500],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  String _formatTime(DateTime time) {
    final now = DateTime.now();
    final difference = now.difference(time);

    if (difference.inSeconds < 60) {
      return 'just now';
    } else if (difference.inMinutes < 60) {
      return '${difference.inMinutes}m ago';
    } else if (difference.inHours < 24) {
      return '${difference.inHours}h ago';
    } else {
      return '${difference.inDays}d ago';
    }
  }
}

import 'package:logger/logger.dart';

final logger = Logger();
