"""Setup script for the Flask application."""
from setuptools import find_packages, setup

setup(
    name="flask-hexagonal-boilerplate",
    version="1.0.0",
    description="Flask application with hexagonal architecture",
    author="Your Name",
    author_email="your.email@example.com",
    packages=find_packages(exclude=["tests*"]),
    python_requires=">=3.11",
    install_requires=[
        "Flask>=3.0.0",
        "SQLAlchemy>=2.0.23",
        "Flask-SQLAlchemy>=3.1.1",
        "psycopg2-binary>=2.9.9",
        "Flask-Migrate>=4.0.5",
        "python-dotenv>=1.0.0",
    ],
    extras_require={
        "dev": [
            "pytest>=7.4.3",
            "pytest-cov>=4.1.0",
            "pytest-flask>=1.3.0",
            "black>=23.12.1",
            "pylint>=3.0.3",
            "mypy>=1.7.1",
        ],
    },
)
