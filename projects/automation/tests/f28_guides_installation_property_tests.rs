/// Property-based tests for F28 - Installation Guides feature
///
/// These tests validate the correctness properties defined in the design document:
/// - Property 1: Platform guides completeness
/// - Property 2: Installation verification
///
/// Feature: f28-guides
/// Validates: Requirements F28-1.1, F28-1.2, F28-1.3, F28-1.4
use std::fs;
use std::path::Path;

#[test]
fn test_platform_guides_exist() {
    // Property 1: Platform guides completeness
    // For any platform (Linux, macOS, Windows), the installation guide SHALL include
    // system requirements, download instructions, installation steps, and verification steps.

    let platforms = vec!["linux", "macos", "windows"];
    let docs_dir = "automation/docs/installation";

    for platform in platforms {
        let guide_path = format!("{}/{}-installation.md", docs_dir, platform);
        assert!(
            Path::new(&guide_path).exists(),
            "Installation guide for {} should exist at {}",
            platform,
            guide_path
        );
    }
}

#[test]
fn test_linux_guide_contains_required_sections() {
    // Property 1: Platform guides completeness (Linux)
    // Validates: Requirements F28-1.1

    let guide_path = "automation/docs/installation/linux-installation.md";
    let content = fs::read_to_string(guide_path).expect("Failed to read Linux installation guide");

    // Check for required sections
    let required_sections = vec![
        "System Requirements",
        "Download Instructions",
        "Installation Steps",
        "Verification Steps",
        "Troubleshooting",
    ];

    for section in required_sections {
        assert!(
            content.contains(section),
            "Linux guide should contain '{}' section",
            section
        );
    }
}

#[test]
fn test_macos_guide_contains_required_sections() {
    // Property 1: Platform guides completeness (macOS)
    // Validates: Requirements F28-1.2

    let guide_path = "automation/docs/installation/macos-installation.md";
    let content = fs::read_to_string(guide_path).expect("Failed to read macOS installation guide");

    // Check for required sections
    let required_sections = vec![
        "System Requirements",
        "Download Instructions",
        "Installation Steps",
        "Verification Steps",
        "Troubleshooting",
    ];

    for section in required_sections {
        assert!(
            content.contains(section),
            "macOS guide should contain '{}' section",
            section
        );
    }
}

#[test]
fn test_windows_guide_contains_required_sections() {
    // Property 1: Platform guides completeness (Windows)
    // Validates: Requirements F28-1.3

    let guide_path = "automation/docs/installation/windows-installation.md";
    let content =
        fs::read_to_string(guide_path).expect("Failed to read Windows installation guide");

    // Check for required sections
    let required_sections = vec![
        "System Requirements",
        "Download Instructions",
        "Installation Steps",
        "Verification Steps",
        "Troubleshooting",
    ];

    for section in required_sections {
        assert!(
            content.contains(section),
            "Windows guide should contain '{}' section",
            section
        );
    }
}

#[test]
fn test_guides_contain_verification_steps() {
    // Property 2: Installation verification
    // For any platform, following the installation steps in the guide SHALL result
    // in an executable binary accessible from the command line.
    // Validates: Requirements F28-1.4

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for verification section
        assert!(
            content.contains("Verification Steps"),
            "{} guide should contain 'Verification Steps' section",
            platform
        );

        // Check for verification commands
        assert!(
            content.contains("wst --help") || content.contains("wst --version"),
            "{} guide should contain verification commands (wst --help or wst --version)",
            platform
        );
    }
}

#[test]
fn test_guides_contain_troubleshooting() {
    // Property 2: Installation verification (troubleshooting)
    // Guides should include troubleshooting section for common issues
    // Validates: Requirements F28-1.4

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for troubleshooting section
        assert!(
            content.contains("Troubleshooting"),
            "{} guide should contain 'Troubleshooting' section",
            platform
        );

        // Check for at least one issue/solution pair
        assert!(
            content.contains("Issue:") && content.contains("Solution:"),
            "{} guide should contain at least one Issue/Solution pair",
            platform
        );
    }
}

#[test]
fn test_guides_contain_system_requirements() {
    // Property 1: Platform guides completeness (system requirements)
    // Each guide should document system requirements
    // Validates: Requirements F28-1.1, F28-1.2, F28-1.3

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for system requirements
        assert!(
            content.contains("Operating System") || content.contains("OS"),
            "{} guide should document operating system requirements",
            platform
        );

        assert!(
            content.contains("Disk Space") || content.contains("disk space"),
            "{} guide should document disk space requirements",
            platform
        );
    }
}

#[test]
fn test_guides_contain_download_instructions() {
    // Property 1: Platform guides completeness (download instructions)
    // Each guide should include download instructions
    // Validates: Requirements F28-1.1, F28-1.2, F28-1.3

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for download instructions
        assert!(
            content.contains("Download") || content.contains("download"),
            "{} guide should contain download instructions",
            platform
        );

        // Check for binary reference
        assert!(
            content.contains("wst") || content.contains("binary"),
            "{} guide should reference the wst binary",
            platform
        );
    }
}

#[test]
fn test_guides_contain_installation_steps() {
    // Property 1: Platform guides completeness (installation steps)
    // Each guide should include step-by-step installation instructions
    // Validates: Requirements F28-1.1, F28-1.2, F28-1.3

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for installation steps section
        assert!(
            content.contains("Installation Steps"),
            "{} guide should contain 'Installation Steps' section",
            platform
        );

        // Check for numbered steps or step markers
        assert!(
            content.contains("Step 1") || content.contains("step 1") || content.contains("1."),
            "{} guide should contain numbered installation steps",
            platform
        );
    }
}

#[test]
fn test_guides_are_valid_markdown() {
    // Property 1: Platform guides completeness (markdown validity)
    // All guides should be valid Markdown files
    // Validates: Requirements F28-1.1, F28-1.2, F28-1.3

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for markdown heading
        assert!(
            content.starts_with("#"),
            "{} guide should start with a markdown heading",
            platform
        );

        // Check for balanced code blocks
        let code_block_count = content.matches("```").count();
        assert_eq!(
            code_block_count % 2,
            0,
            "{} guide should have balanced code blocks (found {} backticks)",
            platform,
            code_block_count
        );
    }
}

#[test]
fn test_guides_contain_next_steps() {
    // Property 2: Installation verification (next steps)
    // Guides should include next steps after successful installation
    // Validates: Requirements F28-1.4

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Check for next steps section
        assert!(
            content.contains("Next Steps") || content.contains("next steps"),
            "{} guide should contain 'Next Steps' section",
            platform
        );
    }
}

#[test]
fn test_installation_verification_executable_binary() {
    // Property 2: Installation verification
    // For any platform, following the installation steps in the guide SHALL result
    // in an executable binary accessible from the command line.
    // Validates: Requirements F28-1.4
    //
    // **Feature: f28-guides, Property 2: Installation verification**
    // **Validates: Requirements F28-1.4**

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Verify that the guide mentions the binary name
        assert!(
            content.contains("wst") || content.contains("binary"),
            "{} guide should reference the executable binary (wst)",
            platform
        );

        // Verify that the guide includes verification steps that check for executable
        assert!(
            content.contains("Verification Steps"),
            "{} guide should include verification steps to confirm executable binary",
            platform
        );

        // Verify that verification steps include a command to test the binary
        assert!(
            content.contains("wst --help")
                || content.contains("wst --version")
                || content.contains("wst -h")
                || content.contains("./wst")
                || content.contains("wst.exe"),
            "{} guide should include a command to verify the binary works (e.g., 'wst --help')",
            platform
        );

        // Verify that the guide explains how to make the binary accessible from command line
        assert!(
            content.contains("PATH")
                || content.contains("path")
                || content.contains("command line")
                || content.contains("terminal")
                || content.contains("shell"),
            "{} guide should explain how to make the binary accessible from the command line",
            platform
        );
    }
}

#[test]
fn test_installation_verification_expected_output() {
    // Property 2: Installation verification (expected output)
    // Guides should document what successful installation looks like
    // Validates: Requirements F28-1.4
    //
    // **Feature: f28-guides, Property 2: Installation verification**
    // **Validates: Requirements F28-1.4**

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Verify that the guide includes expected output for verification
        assert!(
            content.contains("Expected Output")
                || content.contains("expected output")
                || content.contains("should see")
                || content.contains("will display"),
            "{} guide should document expected output for verification steps",
            platform
        );

        // Verify that the guide includes success criteria
        assert!(
            content.contains("Success")
                || content.contains("success")
                || content.contains("Congratulations")
                || content.contains("successfully"),
            "{} guide should include success criteria or congratulations message",
            platform
        );
    }
}

#[test]
fn test_installation_verification_troubleshooting_coverage() {
    // Property 2: Installation verification (troubleshooting)
    // Guides should include troubleshooting for common installation issues
    // Validates: Requirements F28-1.4
    //
    // **Feature: f28-guides, Property 2: Installation verification**
    // **Validates: Requirements F28-1.4**

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Verify troubleshooting section exists
        assert!(
            content.contains("Troubleshooting"),
            "{} guide should have a Troubleshooting section",
            platform
        );

        // Verify troubleshooting includes common issues
        assert!(
            content.contains("Issue:")
                || content.contains("Problem:")
                || content.contains("Error:"),
            "{} guide should document common issues in troubleshooting",
            platform
        );

        // Verify troubleshooting includes solutions
        assert!(
            content.contains("Solution:")
                || content.contains("Fix:")
                || content.contains("Resolution:"),
            "{} guide should provide solutions for common issues",
            platform
        );

        // Verify troubleshooting covers binary not found or not executable
        assert!(
            content.contains("not found")
                || content.contains("not executable")
                || content.contains("permission")
                || content.contains("PATH"),
            "{} guide should address common binary execution issues in troubleshooting",
            platform
        );
    }
}

#[test]
fn test_installation_verification_prerequisites() {
    // Property 2: Installation verification (prerequisites)
    // Guides should document prerequisites needed for successful installation
    // Validates: Requirements F28-1.4
    //
    // **Feature: f28-guides, Property 2: Installation verification**
    // **Validates: Requirements F28-1.4**

    let platforms = vec![
        (
            "linux",
            "automation/docs/installation/linux-installation.md",
        ),
        (
            "macos",
            "automation/docs/installation/macos-installation.md",
        ),
        (
            "windows",
            "automation/docs/installation/windows-installation.md",
        ),
    ];

    for (platform, guide_path) in platforms {
        let content = fs::read_to_string(guide_path)
            .unwrap_or_else(|_| panic!("Failed to read {} installation guide", platform));

        // Verify prerequisites section exists
        assert!(
            content.contains("Prerequisites")
                || content.contains("Requirements")
                || content.contains("System Requirements"),
            "{} guide should document prerequisites or system requirements",
            platform
        );

        // Verify prerequisites include OS version
        assert!(
            content.contains("version")
                || content.contains("Version")
                || content.contains("OS")
                || content.contains("operating system"),
            "{} guide should specify OS version requirements",
            platform
        );

        // Verify prerequisites include disk space
        assert!(
            content.contains("Disk Space")
                || content.contains("disk space")
                || content.contains("storage")
                || content.contains("MB")
                || content.contains("GB"),
            "{} guide should specify disk space requirements",
            platform
        );
    }
}
