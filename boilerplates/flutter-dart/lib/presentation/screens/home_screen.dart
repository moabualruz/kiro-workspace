import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../application/providers/providers.dart';
import '../widgets/network_status_bar.dart';
import '../widgets/task_form.dart';
import '../widgets/task_list.dart';

class HomeScreen extends ConsumerWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final tasksAsync = ref.watch(tasksStreamProvider);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Offline-First Task Manager'),
        bottom: const PreferredSize(
          preferredSize: Size.fromHeight(48),
          child: NetworkStatusBar(),
        ),
      ),
      body: tasksAsync.when(
        data: (tasks) => Column(
          children: [
            const Padding(
              padding: EdgeInsets.all(16.0),
              child: TaskForm(),
            ),
            const Divider(),
            Expanded(
              child: TaskList(tasks: tasks),
            ),
          ],
        ),
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (error, stack) => Center(
          child: Text('Error: $error'),
        ),
      ),
    );
  }
}
