import axios, { AxiosInstance, AxiosRequestConfig, AxiosError } from 'axios';
import axiosRetry from 'axios-retry';
import CircuitBreaker from 'opossum';

/**
 * HTTP client for {{ServiceName}} API.
 * Implements resilience patterns: retry logic, circuit breaker, timeout handling.
 */
export class {{ServiceName}}ApiClient {
  private readonly client: AxiosInstance;
  private readonly circuitBreaker: CircuitBreaker;

  constructor(
    private readonly baseUrl: string,
    private readonly timeout: number = 5000,
    private readonly maxRetries: number = 3,
  ) {
    this.client = this.createAxiosClient();
    this.circuitBreaker = this.createCircuitBreaker();
  }

  /**
   * Create configured Axios client with retry logic
   */
  private createAxiosClient(): AxiosInstance {
    const client = axios.create({
      baseURL: this.baseUrl,
      timeout: this.timeout,
      headers: {
        'Content-Type': 'application/json',
        'Accept': 'application/json',
      },
    });

    // Configure retry logic
    axiosRetry(client, {
      retries: this.maxRetries,
      retryDelay: axiosRetry.exponentialDelay,
      retryCondition: (error: AxiosError) => {
        // Retry on network errors and 5xx responses
        return (
          axiosRetry.isNetworkOrIdempotentRequestError(error) ||
          (error.response?.status ?? 0) >= 500
        );
      },
    });

    // Request interceptor for authentication
    client.interceptors.request.use(
      (config) => {
        // Add authentication token if available
        const token = this.getAuthToken();
        if (token) {
          config.headers.Authorization = `Bearer ${token}`;
        }
        return config;
      },
      (error) => Promise.reject(error),
    );

    // Response interceptor for error handling
    client.interceptors.response.use(
      (response) => response,
      (error: AxiosError) => {
        return Promise.reject(this.handleError(error));
      },
    );

    return client;
  }

  /**
   * Create circuit breaker for fault tolerance
   */
  private createCircuitBreaker(): CircuitBreaker {
    const breaker = new CircuitBreaker(
      async (fn: () => Promise<any>) => fn(),
      {
        timeout: this.timeout,
        errorThresholdPercentage: 50,
        resetTimeout: 30000, // 30 seconds
      },
    );

    breaker.on('open', () => {
      console.warn(`Circuit breaker opened for ${this.baseUrl}`);
    });

    breaker.on('halfOpen', () => {
      console.info(`Circuit breaker half-open for ${this.baseUrl}`);
    });

    breaker.on('close', () => {
      console.info(`Circuit breaker closed for ${this.baseUrl}`);
    });

    return breaker;
  }

  /**
   * Get authentication token (implement based on your auth strategy)
   */
  private getAuthToken(): string | null {
    // TODO: Implement token retrieval logic
    // Example: return localStorage.getItem('auth_token');
    return null;
  }

  /**
   * Handle API errors and convert to domain exceptions
   */
  private handleError(error: AxiosError): ApiClientError {
    if (error.response) {
      // Server responded with error status
      return new ApiClientError(
        `API error: ${error.response.status} - ${error.response.statusText}`,
        error.response.status,
        error.response.data,
      );
    } else if (error.request) {
      // Request made but no response received
      return new ApiClientError(
        'Network error: No response from server',
        0,
        null,
      );
    } else {
      // Error setting up the request
      return new ApiClientError(
        `Request error: ${error.message}`,
        0,
        null,
      );
    }
  }

  /**
   * Execute GET request with circuit breaker
   */
  async get<T>(
    path: string,
    config?: AxiosRequestConfig,
  ): Promise<T> {
    return this.circuitBreaker.fire(async () => {
      const response = await this.client.get<T>(path, config);
      return response.data;
    });
  }

  /**
   * Execute POST request with circuit breaker
   */
  async post<T, D = any>(
    path: string,
    data?: D,
    config?: AxiosRequestConfig,
  ): Promise<T> {
    return this.circuitBreaker.fire(async () => {
      const response = await this.client.post<T>(path, data, config);
      return response.data;
    });
  }

  /**
   * Execute PUT request with circuit breaker
   */
  async put<T, D = any>(
    path: string,
    data?: D,
    config?: AxiosRequestConfig,
  ): Promise<T> {
    return this.circuitBreaker.fire(async () => {
      const response = await this.client.put<T>(path, data, config);
      return response.data;
    });
  }

  /**
   * Execute PATCH request with circuit breaker
   */
  async patch<T, D = any>(
    path: string,
    data?: D,
    config?: AxiosRequestConfig,
  ): Promise<T> {
    return this.circuitBreaker.fire(async () => {
      const response = await this.client.patch<T>(path, data, config);
      return response.data;
    });
  }

  /**
   * Execute DELETE request with circuit breaker
   */
  async delete<T>(
    path: string,
    config?: AxiosRequestConfig,
  ): Promise<T> {
    return this.circuitBreaker.fire(async () => {
      const response = await this.client.delete<T>(path, config);
      return response.data;
    });
  }

  // Add domain-specific methods here
  // Example:
  // async get{{Resource}}(id: string): Promise<{{Resource}}Response> {
  //   return this.get<{{Resource}}Response>(`/{{resources}}/${id}`);
  // }
  //
  // async create{{Resource}}(data: Create{{Resource}}Request): Promise<{{Resource}}Response> {
  //   return this.post<{{Resource}}Response>(`/{{resources}}`, data);
  // }
  //
  // async update{{Resource}}(id: string, data: Update{{Resource}}Request): Promise<{{Resource}}Response> {
  //   return this.put<{{Resource}}Response>(`/{{resources}}/${id}`, data);
  // }
  //
  // async delete{{Resource}}(id: string): Promise<void> {
  //   return this.delete<void>(`/{{resources}}/${id}`);
  // }
}

/**
 * API client error with status code and response data
 */
export class ApiClientError extends Error {
  constructor(
    message: string,
    public readonly statusCode: number,
    public readonly responseData: any,
  ) {
    super(message);
    this.name = 'ApiClientError';
  }

  isNetworkError(): boolean {
    return this.statusCode === 0;
  }

  isClientError(): boolean {
    return this.statusCode >= 400 && this.statusCode < 500;
  }

  isServerError(): boolean {
    return this.statusCode >= 500;
  }
}
