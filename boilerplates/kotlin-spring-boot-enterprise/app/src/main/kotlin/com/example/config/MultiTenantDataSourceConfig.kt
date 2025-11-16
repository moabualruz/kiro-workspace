package com.example.config

import com.example.shared.tenant.TenantContext
import com.zaxxer.hikari.HikariDataSource
import org.hibernate.cfg.AvailableSettings
import org.hibernate.context.spi.CurrentTenantIdentifierResolver
import org.hibernate.engine.jdbc.connections.spi.MultiTenantConnectionProvider
import org.springframework.boot.autoconfigure.orm.jpa.JpaProperties
import org.springframework.boot.context.properties.ConfigurationProperties
import org.springframework.boot.jdbc.DataSourceBuilder
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.springframework.orm.jpa.JpaVendorAdapter
import org.springframework.orm.jpa.LocalContainerEntityManagerFactoryBean
import org.springframework.orm.jpa.vendor.HibernateJpaVendorAdapter
import java.sql.Connection
import javax.sql.DataSource

/**
 * Multi-tenant data source configuration using schema-per-tenant pattern.
 * Each tenant gets its own schema in the same database.
 */
@Configuration
class MultiTenantDataSourceConfig {

    @Bean
    @ConfigurationProperties(prefix = "spring.datasource")
    fun dataSource(): DataSource {
        return DataSourceBuilder.create()
            .type(HikariDataSource::class.java)
            .build()
    }

    @Bean
    fun currentTenantIdentifierResolver(): CurrentTenantIdentifierResolver {
        return object : CurrentTenantIdentifierResolver<String> {
            override fun resolveCurrentTenantIdentifier(): String {
                return TenantContext.getTenantId() ?: "public"
            }

            override fun validateExistingCurrentSessions(): Boolean = false
        }
    }

    @Bean
    fun multiTenantConnectionProvider(dataSource: DataSource): MultiTenantConnectionProvider<String> {
        return object : MultiTenantConnectionProvider<String> {
            override fun getAnyConnection(): Connection {
                return dataSource.connection
            }

            override fun releaseAnyConnection(connection: Connection) {
                connection.close()
            }

            override fun getConnection(tenantIdentifier: String): Connection {
                val connection = dataSource.connection
                connection.schema = tenantIdentifier
                return connection
            }

            override fun releaseConnection(tenantIdentifier: String, connection: Connection) {
                connection.schema = "public"
                connection.close()
            }

            override fun supportsAggressiveRelease(): Boolean = false

            override fun isUnwrappableAs(unwrapType: Class<*>): Boolean = false

            override fun <T : Any?> unwrap(unwrapType: Class<T>): T {
                throw UnsupportedOperationException("Cannot unwrap")
            }
        }
    }

    @Bean
    fun entityManagerFactory(
        dataSource: DataSource,
        jpaProperties: JpaProperties,
        multiTenantConnectionProvider: MultiTenantConnectionProvider<String>,
        currentTenantIdentifierResolver: CurrentTenantIdentifierResolver<String>
    ): LocalContainerEntityManagerFactoryBean {
        val properties = jpaProperties.properties.toMutableMap()
        properties[AvailableSettings.MULTI_TENANT_CONNECTION_PROVIDER] = multiTenantConnectionProvider
        properties[AvailableSettings.MULTI_TENANT_IDENTIFIER_RESOLVER] = currentTenantIdentifierResolver

        val em = LocalContainerEntityManagerFactoryBean()
        em.dataSource = dataSource
        em.setPackagesToScan("com.example")
        
        val vendorAdapter: JpaVendorAdapter = HibernateJpaVendorAdapter()
        em.jpaVendorAdapter = vendorAdapter
        em.setJpaPropertyMap(properties)
        
        return em
    }
}
