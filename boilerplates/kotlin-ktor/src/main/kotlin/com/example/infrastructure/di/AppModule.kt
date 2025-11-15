package com.example.infrastructure.di

import com.example.application.usecases.*
import com.example.domain.repositories.TaskRepository
import com.example.infrastructure.persistence.TaskRepositoryImpl
import org.koin.dsl.module

/**
 * Koin dependency injection module.
 * Wires together all application components.
 */
val appModule = module {
    // Repositories (Infrastructure -> Domain)
    single<TaskRepository> { TaskRepositoryImpl() }
    
    // Use Cases (Application layer)
    single { CreateTaskUseCase(get()) }
    single { GetTaskUseCase(get()) }
    single { ListTasksUseCase(get()) }
    single { CompleteTaskUseCase(get()) }
    single { DeleteTaskUseCase(get()) }
}
