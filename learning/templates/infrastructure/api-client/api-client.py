"""HTTP client for {{ServiceName}} API with resilience patterns."""

import asyncio
from typing import Any, Dict, Optional, TypeVar
from urllib.parse import urljoin

import httpx
from tenacity import (
    retry,
    stop_after_attempt,
    wait_exponential,
    retry_if_exception_type,
)

T = TypeVar('T')


class {{ServiceName}}ApiClient:
    """
    HTTP client for {{ServiceName}} API.
    Implements resilience patterns: retry logic, circuit breaker, timeout handling.
    """

    def __init__(
        self,
        base_url: str,
        timeout: float = 5.0,
        max_retries: int = 3,
        api_key: Optional[str] = None,
    ):
        """
        Initialize API client.
        
        Args:
            base_url: Base URL of the API
            timeout: Request timeout in seconds
            max_retries: Maximum number of retry attempts
            api_key: Optional API key for authentication
        """
        self.base_url = base_url.rstrip('/')
        self.timeout = timeout
        self.max_retries = max_retries
        self.api_key = api_key
        
        # Circuit breaker state
        self._failure_count = 0
        self._failure_threshold = 5
        self._recovery_timeout = 30.0
        self._circuit_open = False
        self._circuit_open_time: Optional[float] = None
        
        # Create HTTP client
        self._client = self._create_client()

    def _create_client(self) -> httpx.AsyncClient:
        """Create configured HTTP client."""
        headers = {
            'Content-Type': 'application/json',
            'Accept': 'application/json',
        }
        
        if self.api_key:
            headers['Authorization'] = f'Bearer {self.api_key}'
        
        return httpx.AsyncClient(
            base_url=self.base_url,
            timeout=self.timeout,
            headers=headers,
        )

    async def close(self) -> None:
        """Close the HTTP client."""
        await self._client.aclose()

    async def __aenter__(self):
        """Async context manager entry."""
        return self

    async def __aexit__(self, exc_type, exc_val, exc_tb):
        """Async context manager exit."""
        await self.close()

    def _check_circuit_breaker(self) -> None:
        """Check circuit breaker state."""
        if not self._circuit_open:
            return
        
        # Check if recovery timeout has passed
        if self._circuit_open_time is not None:
            elapsed = asyncio.get_event_loop().time() - self._circuit_open_time
            if elapsed >= self._recovery_timeout:
                # Try to close circuit (half-open state)
                self._circuit_open = False
                self._failure_count = 0
                print(f"Circuit breaker half-open for {self.base_url}")
            else:
                raise CircuitBreakerOpenError(
                    f"Circuit breaker is open for {self.base_url}"
                )

    def _record_success(self) -> None:
        """Record successful request."""
        if self._failure_count > 0:
            self._failure_count = 0
            if self._circuit_open:
                self._circuit_open = False
                print(f"Circuit breaker closed for {self.base_url}")

    def _record_failure(self) -> None:
        """Record failed request."""
        self._failure_count += 1
        
        if self._failure_count >= self._failure_threshold and not self._circuit_open:
            self._circuit_open = True
            self._circuit_open_time = asyncio.get_event_loop().time()
            print(f"Circuit breaker opened for {self.base_url}")

    @retry(
        stop=stop_after_attempt(3),
        wait=wait_exponential(multiplier=1, min=1, max=10),
        retry=retry_if_exception_type((httpx.NetworkError, httpx.TimeoutException)),
    )
    async def _request(
        self,
        method: str,
        path: str,
        **kwargs: Any,
    ) -> httpx.Response:
        """
        Execute HTTP request with retry logic and circuit breaker.
        
        Args:
            method: HTTP method
            path: Request path
            **kwargs: Additional request arguments
            
        Returns:
            HTTP response
            
        Raises:
            ApiClientError: If request fails
            CircuitBreakerOpenError: If circuit breaker is open
        """
        self._check_circuit_breaker()
        
        try:
            response = await self._client.request(method, path, **kwargs)
            response.raise_for_status()
            self._record_success()
            return response
        except httpx.HTTPStatusError as e:
            self._record_failure()
            raise ApiClientError(
                f"HTTP error: {e.response.status_code} - {e.response.text}",
                status_code=e.response.status_code,
                response_data=e.response.text,
            ) from e
        except (httpx.NetworkError, httpx.TimeoutException) as e:
            self._record_failure()
            raise ApiClientError(
                f"Network error: {str(e)}",
                status_code=0,
                response_data=None,
            ) from e
        except Exception as e:
            self._record_failure()
            raise ApiClientError(
                f"Request error: {str(e)}",
                status_code=0,
                response_data=None,
            ) from e

    async def get(
        self,
        path: str,
        params: Optional[Dict[str, Any]] = None,
        **kwargs: Any,
    ) -> Dict[str, Any]:
        """
        Execute GET request.
        
        Args:
            path: Request path
            params: Query parameters
            **kwargs: Additional request arguments
            
        Returns:
            Response data as dictionary
        """
        response = await self._request('GET', path, params=params, **kwargs)
        return response.json()

    async def post(
        self,
        path: str,
        json: Optional[Dict[str, Any]] = None,
        **kwargs: Any,
    ) -> Dict[str, Any]:
        """
        Execute POST request.
        
        Args:
            path: Request path
            json: Request body as JSON
            **kwargs: Additional request arguments
            
        Returns:
            Response data as dictionary
        """
        response = await self._request('POST', path, json=json, **kwargs)
        return response.json()

    async def put(
        self,
        path: str,
        json: Optional[Dict[str, Any]] = None,
        **kwargs: Any,
    ) -> Dict[str, Any]:
        """
        Execute PUT request.
        
        Args:
            path: Request path
            json: Request body as JSON
            **kwargs: Additional request arguments
            
        Returns:
            Response data as dictionary
        """
        response = await self._request('PUT', path, json=json, **kwargs)
        return response.json()

    async def patch(
        self,
        path: str,
        json: Optional[Dict[str, Any]] = None,
        **kwargs: Any,
    ) -> Dict[str, Any]:
        """
        Execute PATCH request.
        
        Args:
            path: Request path
            json: Request body as JSON
            **kwargs: Additional request arguments
            
        Returns:
            Response data as dictionary
        """
        response = await self._request('PATCH', path, json=json, **kwargs)
        return response.json()

    async def delete(
        self,
        path: str,
        **kwargs: Any,
    ) -> Optional[Dict[str, Any]]:
        """
        Execute DELETE request.
        
        Args:
            path: Request path
            **kwargs: Additional request arguments
            
        Returns:
            Response data as dictionary, or None if no content
        """
        response = await self._request('DELETE', path, **kwargs)
        if response.status_code == 204:
            return None
        return response.json()

    # Add domain-specific methods here
    # Example:
    # async def get_{{resource}}(self, resource_id: str) -> Dict[str, Any]:
    #     """Get {{resource}} by ID."""
    #     return await self.get(f'/{{resources}}/{resource_id}')
    #
    # async def create_{{resource}}(self, data: Dict[str, Any]) -> Dict[str, Any]:
    #     """Create new {{resource}}."""
    #     return await self.post('/{{resources}}', json=data)
    #
    # async def update_{{resource}}(self, resource_id: str, data: Dict[str, Any]) -> Dict[str, Any]:
    #     """Update {{resource}}."""
    #     return await self.put(f'/{{resources}}/{resource_id}', json=data)
    #
    # async def delete_{{resource}}(self, resource_id: str) -> None:
    #     """Delete {{resource}}."""
    #     await self.delete(f'/{{resources}}/{resource_id}')


class ApiClientError(Exception):
    """Exception raised when API client operations fail."""
    
    def __init__(
        self,
        message: str,
        status_code: int = 0,
        response_data: Any = None,
    ):
        """
        Initialize API client error.
        
        Args:
            message: Error message
            status_code: HTTP status code (0 for network errors)
            response_data: Response data if available
        """
        super().__init__(message)
        self.status_code = status_code
        self.response_data = response_data

    def is_network_error(self) -> bool:
        """Check if error is a network error."""
        return self.status_code == 0

    def is_client_error(self) -> bool:
        """Check if error is a client error (4xx)."""
        return 400 <= self.status_code < 500

    def is_server_error(self) -> bool:
        """Check if error is a server error (5xx)."""
        return self.status_code >= 500


class CircuitBreakerOpenError(Exception):
    """Exception raised when circuit breaker is open."""
    pass
