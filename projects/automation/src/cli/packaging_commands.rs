//! Packaging CLI commands
//!
//! Provides CLI commands for distribution packaging operations:
//! - `package init` - Initialize distribution directory
//! - `package create` - Generate packages for all platforms
//! - `package checksum` - Generate checksums for packages
//! - `package verify` - Verify packages and checksums
//! - `package reproducibility` - Verify reproducibility across builds

use crate::infrastructure::packaging::checksum::ChecksumGeneratorImpl;
use crate::infrastructure::packaging::prelude::*;
use clap::Subcommand;
use std::path::PathBuf;

/// Packaging subcommands
#[derive(Subcommand, Debug)]
pub enum PackageCommands {
    /// Initialize distribution directory structure
    Init {
        /// Distribution directory path
        #[arg(value_name = "PATH")]
        dist_dir: PathBuf,

        /// Force initialization even if directory exists
        #[arg(short, long)]
        force: bool,
    },

    /// Generate distribution packages for all platforms
    Create {
        /// Distribution directory path
        #[arg(value_name = "PATH")]
        dist_dir: PathBuf,

        /// Artifacts directory containing binaries and assets
        #[arg(value_name = "ARTIFACTS_DIR")]
        artifacts_dir: PathBuf,

        /// Platforms to package (comma-separated: linux-x86_64, macos-x86_64, windows-x86_64, etc.)
        #[arg(
            short,
            long,
            default_value = "linux-x86_64,macos-x86_64,windows-x86_64"
        )]
        platforms: String,

        /// Skip metadata recording
        #[arg(long)]
        skip_metadata: bool,
    },

    /// Generate checksums for packages
    Checksum {
        /// Distribution directory path
        #[arg(value_name = "PATH")]
        dist_dir: PathBuf,

        /// Specific package files to checksum (if not specified, checksums all packages)
        #[arg(value_name = "PACKAGES")]
        packages: Option<Vec<PathBuf>>,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Verify packages and checksums
    Verify {
        /// Distribution directory path
        #[arg(value_name = "PATH")]
        dist_dir: PathBuf,

        /// Verify checksums against stored values
        #[arg(long)]
        checksums: bool,

        /// Verify archive integrity
        #[arg(long)]
        integrity: bool,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Verify reproducibility across builds
    Reproducibility {
        /// First build directory
        #[arg(value_name = "BUILD1_DIR")]
        build1_dir: PathBuf,

        /// Second build directory
        #[arg(value_name = "BUILD2_DIR")]
        build2_dir: PathBuf,

        /// Build ID for first build (for reporting)
        #[arg(long, default_value = "build1")]
        build1_id: String,

        /// Build ID for second build (for reporting)
        #[arg(long, default_value = "build2")]
        build2_id: String,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
}

/// Handler for packaging commands
pub struct PackageCommandHandler;

impl PackageCommandHandler {
    /// Handle package init command
    pub async fn handle_init(dist_dir: PathBuf, force: bool) -> anyhow::Result<()> {
        let dir_manager = DirectoryManager::new(&dist_dir);

        if dist_dir.exists() && !force {
            return Err(anyhow::anyhow!(
                "Distribution directory already exists. Use --force to overwrite."
            ));
        }

        dir_manager.initialize()?;
        println!(
            "✓ Distribution directory initialized at {}",
            dist_dir.display()
        );
        Ok(())
    }

    /// Handle package create command
    pub async fn handle_create(
        dist_dir: PathBuf,
        artifacts_dir: PathBuf,
        platforms: String,
        skip_metadata: bool,
    ) -> anyhow::Result<()> {
        use std::fs;

        // Validate artifacts directory exists
        if !artifacts_dir.exists() {
            return Err(anyhow::anyhow!(
                "Artifacts directory does not exist: {}",
                artifacts_dir.display()
            ));
        }

        // Collect artifacts
        let mut artifacts = Vec::new();
        for entry in fs::read_dir(&artifacts_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                artifacts.push(path);
            }
        }

        if artifacts.is_empty() {
            return Err(anyhow::anyhow!(
                "No artifacts found in {}",
                artifacts_dir.display()
            ));
        }

        // Parse platforms
        let platform_strs: Vec<&str> = platforms.split(',').map(|s| s.trim()).collect();
        let mut parsed_platforms = Vec::new();
        for platform_str in platform_strs {
            parsed_platforms.push(Platform::from_str(platform_str)?);
        }

        // Generate packages for each platform
        let mut packages = Vec::new();
        for platform in parsed_platforms {
            let platform_dir = dist_dir.join(platform.dir_name());
            fs::create_dir_all(&platform_dir)?;

            let generator = PackageGenerator::new(&platform_dir);
            let package = generator.create_package(platform, &artifacts)?;
            println!(
                "✓ Created package: {} ({} bytes)",
                package.filename, package.size
            );
            packages.push(package);
        }

        // Record metadata if not skipped
        if !skip_metadata {
            let metadata_dir = dist_dir.join("metadata");
            fs::create_dir_all(&metadata_dir)?;
            let metadata_manager = MetadataManager::new(&metadata_dir);

            for package in &packages {
                metadata_manager.record_metadata(package)?;
            }
            println!("✓ Recorded metadata for {} packages", packages.len());
        }

        Ok(())
    }

    /// Handle package checksum command
    pub async fn handle_checksum(
        dist_dir: PathBuf,
        packages: Option<Vec<PathBuf>>,
        format: String,
    ) -> anyhow::Result<()> {
        use std::fs;

        let checksum_dir = dist_dir.join("checksums");
        fs::create_dir_all(&checksum_dir)?;

        // Collect packages to checksum
        let mut package_list = Vec::new();
        if let Some(package_paths) = packages {
            for path in package_paths {
                if !path.exists() {
                    return Err(anyhow::anyhow!(
                        "Package file not found: {}",
                        path.display()
                    ));
                }
                let filename = path
                    .file_name()
                    .ok_or_else(|| anyhow::anyhow!("Invalid package path"))?
                    .to_string_lossy()
                    .to_string();
                let size = fs::metadata(&path)?.len();
                package_list.push(Package {
                    platform: Platform::LinuxX86_64, // Placeholder
                    filename,
                    path,
                    size,
                    created_at: chrono::Utc::now(),
                    checksum: None,
                });
            }
        } else {
            // Collect all packages from dist_dir
            for platform_dir in ["linux", "macos", "windows"] {
                let dir = dist_dir.join(platform_dir);
                if dir.exists() {
                    for entry in fs::read_dir(&dir)? {
                        let entry = entry?;
                        let path = entry.path();
                        if path.is_file() {
                            let filename = path
                                .file_name()
                                .ok_or_else(|| anyhow::anyhow!("Invalid package path"))?
                                .to_string_lossy()
                                .to_string();
                            let size = fs::metadata(&path)?.len();
                            package_list.push(Package {
                                platform: Platform::LinuxX86_64, // Placeholder
                                filename,
                                path,
                                size,
                                created_at: chrono::Utc::now(),
                                checksum: None,
                            });
                        }
                    }
                }
            }
        }

        if package_list.is_empty() {
            return Err(anyhow::anyhow!("No packages found to checksum"));
        }

        // Generate checksums
        let checksum_gen = ChecksumGeneratorImpl::new(&checksum_dir);
        let checksum_file = checksum_gen.generate_checksums(&package_list)?;

        // Save checksum file
        let checksum_path = checksum_gen.checksums_file_path();
        fs::write(&checksum_path, checksum_file.to_string())?;

        // Output results
        match format.as_str() {
            "json" => {
                let json = serde_json::json!({
                    "checksums_file": checksum_path.display().to_string(),
                    "entries": checksum_file.entries.len(),
                    "created_at": checksum_file.created_at.to_rfc3339(),
                });
                println!("{}", serde_json::to_string_pretty(&json)?);
            },
            _ => {
                println!(
                    "✓ Generated checksums for {} packages",
                    checksum_file.entries.len()
                );
                println!("✓ Checksums saved to: {}", checksum_path.display());
            },
        }

        Ok(())
    }

    /// Handle package verify command
    pub async fn handle_verify(
        dist_dir: PathBuf,
        checksums: bool,
        integrity: bool,
        format: String,
    ) -> anyhow::Result<()> {
        use std::fs;

        let mut results = serde_json::json!({
            "dist_dir": dist_dir.display().to_string(),
            "checksums_verified": false,
            "integrity_verified": false,
        });

        // Verify checksums if requested
        if checksums {
            let checksum_dir = dist_dir.join("checksums");
            let checksum_path = checksum_dir.join("SHA256SUMS");

            if !checksum_path.exists() {
                return Err(anyhow::anyhow!(
                    "Checksum file not found: {}",
                    checksum_path.display()
                ));
            }

            // Read checksum file
            let checksum_content = fs::read_to_string(&checksum_path)?;
            let checksum_file = ChecksumFile::from_string(&checksum_content)?;

            // Collect packages
            let mut package_list = Vec::new();
            for platform_dir in ["linux", "macos", "windows"] {
                let dir = dist_dir.join(platform_dir);
                if dir.exists() {
                    for entry in fs::read_dir(&dir)? {
                        let entry = entry?;
                        let path = entry.path();
                        if path.is_file() {
                            let filename = path
                                .file_name()
                                .ok_or_else(|| anyhow::anyhow!("Invalid package path"))?
                                .to_string_lossy()
                                .to_string();
                            let size = fs::metadata(&path)?.len();
                            package_list.push(Package {
                                platform: Platform::LinuxX86_64, // Placeholder
                                filename,
                                path,
                                size,
                                created_at: chrono::Utc::now(),
                                checksum: None,
                            });
                        }
                    }
                }
            }

            // Verify checksums
            let checksum_gen = ChecksumGeneratorImpl::new(&checksum_dir);
            let verification_report =
                checksum_gen.verify_checksums(&checksum_file, &package_list)?;

            results["checksums_verified"] = serde_json::json!(verification_report.all_passed());
            results["checksum_details"] = serde_json::json!({
                "total": verification_report.total,
                "passed": verification_report.passed,
                "failed": verification_report.failed,
            });
        }

        // Verify integrity if requested
        if integrity {
            let verifier = PackageVerifier::new();
            let mut integrity_ok = true;

            for platform_dir in ["linux", "macos", "windows"] {
                let dir = dist_dir.join(platform_dir);
                if dir.exists() {
                    for entry in fs::read_dir(&dir)? {
                        let entry = entry?;
                        let path = entry.path();
                        if path.is_file() {
                            let filename = path
                                .file_name()
                                .ok_or_else(|| anyhow::anyhow!("Invalid package path"))?
                                .to_string_lossy()
                                .to_string();
                            let size = fs::metadata(&path)?.len();
                            let package = Package {
                                platform: Platform::LinuxX86_64, // Placeholder
                                filename,
                                path,
                                size,
                                created_at: chrono::Utc::now(),
                                checksum: None,
                            };

                            if verifier.verify_complete(&package).is_err() {
                                integrity_ok = false;
                            }
                        }
                    }
                }
            }

            results["integrity_verified"] = serde_json::json!(integrity_ok);
        }

        // Output results
        match format.as_str() {
            "json" => {
                println!("{}", serde_json::to_string_pretty(&results)?);
            },
            _ => {
                if checksums {
                    let verified = results["checksums_verified"].as_bool().unwrap_or(false);
                    println!(
                        "✓ Checksums: {}",
                        if verified { "VALID" } else { "INVALID" }
                    );
                }
                if integrity {
                    let verified = results["integrity_verified"].as_bool().unwrap_or(false);
                    println!(
                        "✓ Integrity: {}",
                        if verified { "VALID" } else { "INVALID" }
                    );
                }
            },
        }

        Ok(())
    }

    /// Handle package reproducibility command
    pub async fn handle_reproducibility(
        build1_dir: PathBuf,
        build2_dir: PathBuf,
        build1_id: String,
        build2_id: String,
        format: String,
    ) -> anyhow::Result<()> {
        use std::fs;

        // Collect packages from both builds
        let mut build1_packages = Vec::new();
        let mut build2_packages = Vec::new();

        for entry in fs::read_dir(&build1_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let filename = path
                    .file_name()
                    .ok_or_else(|| anyhow::anyhow!("Invalid package path"))?
                    .to_string_lossy()
                    .to_string();
                let size = fs::metadata(&path)?.len();
                build1_packages.push(Package {
                    platform: Platform::LinuxX86_64, // Placeholder
                    filename,
                    path,
                    size,
                    created_at: chrono::Utc::now(),
                    checksum: None,
                });
            }
        }

        for entry in fs::read_dir(&build2_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let filename = path
                    .file_name()
                    .ok_or_else(|| anyhow::anyhow!("Invalid package path"))?
                    .to_string_lossy()
                    .to_string();
                let size = fs::metadata(&path)?.len();
                build2_packages.push(Package {
                    platform: Platform::LinuxX86_64, // Placeholder
                    filename,
                    path,
                    size,
                    created_at: chrono::Utc::now(),
                    checksum: None,
                });
            }
        }

        // Generate checksums for both builds
        let checksum_gen1 = ChecksumGeneratorImpl::new(&build1_dir);
        let checksum_file1 = checksum_gen1.generate_checksums(&build1_packages)?;

        let checksum_gen2 = ChecksumGeneratorImpl::new(&build2_dir);
        let checksum_file2 = checksum_gen2.generate_checksums(&build2_packages)?;

        // Compare checksums
        let mut reproducible = true;
        let mut differences = Vec::new();

        for (entry1, entry2) in checksum_file1
            .entries
            .iter()
            .zip(checksum_file2.entries.iter())
        {
            if entry1.hash != entry2.hash {
                reproducible = false;
                differences.push(format!(
                    "{}: {} vs {}",
                    entry1.filename, entry1.hash, entry2.hash
                ));
            }
        }

        // Output results
        match format.as_str() {
            "json" => {
                let json = serde_json::json!({
                    "build1_id": build1_id,
                    "build2_id": build2_id,
                    "reproducible": reproducible,
                    "differences": differences,
                });
                println!("{}", serde_json::to_string_pretty(&json)?);
            },
            _ => {
                println!(
                    "✓ Reproducibility: {}",
                    if reproducible {
                        "REPRODUCIBLE"
                    } else {
                        "NOT REPRODUCIBLE"
                    }
                );
                if !differences.is_empty() {
                    println!("\nDifferences found:");
                    for diff in differences {
                        println!("  - {}", diff);
                    }
                }
            },
        }

        Ok(())
    }
}
