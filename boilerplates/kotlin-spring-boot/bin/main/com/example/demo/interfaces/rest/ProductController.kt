package com.example.demo.interfaces.rest

import com.example.demo.application.command.CreateProductCommand
import com.example.demo.application.command.UpdateProductCommand
import com.example.demo.application.dto.ProductDto
import com.example.demo.application.query.GetProductQuery
import com.example.demo.application.usecase.CreateProductUseCase
import com.example.demo.application.usecase.GetProductUseCase
import com.example.demo.application.usecase.ListProductsUseCase
import com.example.demo.application.usecase.UpdateProductUseCase
import com.example.demo.interfaces.rest.request.CreateProductRequest
import com.example.demo.interfaces.rest.request.UpdateProductRequest
import jakarta.validation.Valid
import org.springframework.http.HttpStatus
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*

/**
 * REST controller for Product operations.
 * Primary adapter that handles HTTP requests.
 */
@RestController
@RequestMapping("/api/products")
class ProductController(
    private val createProductUseCase: CreateProductUseCase,
    private val getProductUseCase: GetProductUseCase,
    private val listProductsUseCase: ListProductsUseCase,
    private val updateProductUseCase: UpdateProductUseCase
) {
    
    @PostMapping
    fun createProduct(
        @Valid @RequestBody request: CreateProductRequest
    ): ResponseEntity<ProductDto> {
        val command = CreateProductCommand(
            name = request.name,
            price = request.price,
            sku = request.sku
        )
        val product = createProductUseCase.execute(command)
        return ResponseEntity.status(HttpStatus.CREATED).body(product)
    }
    
    @GetMapping("/{id}")
    fun getProduct(@PathVariable id: String): ResponseEntity<ProductDto> {
        val query = GetProductQuery(id)
        val product = getProductUseCase.execute(query)
        return ResponseEntity.ok(product)
    }
    
    @GetMapping
    fun listProducts(): ResponseEntity<List<ProductDto>> {
        val products = listProductsUseCase.execute()
        return ResponseEntity.ok(products)
    }
    
    @PutMapping("/{id}")
    fun updateProduct(
        @PathVariable id: String,
        @Valid @RequestBody request: UpdateProductRequest
    ): ResponseEntity<ProductDto> {
        val command = UpdateProductCommand(
            id = id,
            name = request.name,
            price = request.price
        )
        val product = updateProductUseCase.execute(command)
        return ResponseEntity.ok(product)
    }
}
