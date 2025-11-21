# CLI Distribution

## Overview

This guide covers specific strategies for distributing command-line tools built with Rust. CLI tools have unique distribution requirements compared to libraries or applications.

## CLI Distribution Channels

### 1. Package Managers (Recommended)

Most convenient for end users.

**Linux**:
- apt (Debian/Ubuntu)
- yum/dnf (Red Hat/Fedora)
- pacman (Arch)
- snap
- flatpak

**macOS**:
- Homebrew (most popular)
- MacPorts

**Windows**:
- Chocolatey
- Scoop
- Windows Package Manager (winget)

**Cross-Platform**:
- crates.io (for Rust developers)

### 2. Direct Binary Download

Simple but requires user management.

**Hosting**:
- GitHub Releases
- Custom web server
- Package repositories

**Advantages**:
- No approval process
- Full control
- Fast updates

**Disadvantages**:
- Manual updates
- User confusion
- Security concerns

### 3. Installation Scripts

Automated installation from script.

**Examples**:
```bash
curl -fsSL https://example.com/install.sh | bash
```

**Advantages**:
- Easy for users
- Automatic updates possible
- Cross-platform

**Disadvantages**:
- Security risks
- Requires shell access
- Platform-specific

## Homebrew Distribution

### Creating a Formula

Create `Formula/myapp.rb`:

```ruby
class Myapp < Formula
  desc "My awesome CLI tool"
  homepage "https://github.com/user/myapp"
  url "https://github.com/user/myapp/archive/v1.0.0.tar.gz"
  sha256 "abc123def456..."
  license "MIT"
  
  depends_on "rust" => :build
  
  def install
    system "cargo", "install", "--locked", "--root", prefix
  end
  
  test do
    system "#{bin}/myapp", "--version"
  end
end
```

### Publishing to Homebrew

1. **Create tap** (optional):
   ```bash
   mkdir homebrew-myapp
   cd homebrew-myapp
   git init
   ```

2. **Add formula**:
   ```bash
   mkdir -p Formula
   cp myapp.rb Formula/
   git add Formula/myapp.rb
   git commit -m "Add myapp formula"
   git push
   ```

3. **Install from tap**:
   ```bash
   brew tap user/myapp
   brew install myapp
   ```

4. **Submit to main Homebrew** (optional):
   - Fork [Homebrew/homebrew-core](https://github.com/Homebrew/homebrew-core)
   - Add formula
   - Submit pull request

### Binary Homebrew Formula

For pre-built binaries:

```ruby
class Myapp < Formula
  desc "My awesome CLI tool"
  homepage "https://github.com/user/myapp"
  version "1.0.0"
  license "MIT"
  
  on_macos do
    on_intel do
      url "https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-apple-darwin.tar.gz"
      sha256 "abc123..."
    end
    on_arm do
      url "https://github.com/user/myapp/releases/download/v1.0.0/myapp-aarch64-apple-darwin.tar.gz"
      sha256 "def456..."
    end
  end
  
  on_linux do
    url "https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "ghi789..."
  end
  
  def install
    bin.install "myapp"
  end
  
  test do
    system "#{bin}/myapp", "--version"
  end
end
```

## Linux Package Distribution

### Debian/Ubuntu (apt)

#### Personal PPA

Create Personal Package Archive:

1. **Create GPG key**:
   ```bash
   gpg --gen-key
   ```

2. **Upload to Launchpad**:
   - Create account at launchpad.net
   - Import GPG key
   - Create PPA

3. **Build and upload**:
   ```bash
   debuild -S
   dput ppa:user/myapp ../myapp_1.0.0_source.changes
   ```

4. **Install**:
   ```bash
   sudo add-apt-repository ppa:user/myapp
   sudo apt update
   sudo apt install myapp
   ```

#### Debian Repository

Host your own repository:

1. **Create repository structure**:
   ```bash
   mkdir -p repo/pool/main/m/myapp
   mkdir -p repo/dists/stable/main/binary-amd64
   ```

2. **Add packages**:
   ```bash
   cp myapp_1.0.0_amd64.deb repo/pool/main/m/myapp/
   ```

3. **Create Packages file**:
   ```bash
   cd repo/dists/stable/main/binary-amd64
   apt-ftparchive packages ../../../pool > Packages
   gzip -k Packages
   ```

4. **Create Release file**:
   ```bash
   apt-ftparchive release . > Release
   gpg --clearsign -o InRelease Release
   ```

5. **Add to sources.list**:
   ```bash
   echo "deb https://example.com/repo stable main" | sudo tee /etc/apt/sources.list.d/myapp.list
   sudo apt update
   sudo apt install myapp
   ```

### Red Hat/Fedora (yum/dnf)

#### Copr Repository

Use Copr for easy RPM hosting:

1. **Create Copr project**:
   - Visit copr.fedorainfracloud.org
   - Create new project

2. **Build package**:
   ```bash
   copr-cli build myapp myapp.spec
   ```

3. **Install**:
   ```bash
   sudo dnf copr enable user/myapp
   sudo dnf install myapp
   ```

### Arch Linux (pacman)

#### AUR (Arch User Repository)

1. **Create PKGBUILD**:
   ```bash
   pkgname=myapp
   pkgver=1.0.0
   pkgrel=1
   pkgdesc="My awesome CLI tool"
   arch=('x86_64' 'aarch64')
   url="https://github.com/user/myapp"
   license=('MIT')
   depends=()
   makedepends=('rust')
   
   source=("$pkgname-$pkgver.tar.gz::https://github.com/user/myapp/archive/v$pkgver.tar.gz")
   sha256sums=('abc123...')
   
   build() {
       cd "$pkgname-$pkgver"
       cargo build --release
   }
   
   package() {
       cd "$pkgname-$pkgver"
       install -Dm755 target/release/myapp "$pkgdir/usr/bin/myapp"
   }
   ```

2. **Submit to AUR**:
   - Create AUR account
   - Push to AUR git repository
   - Users can install with `yay -S myapp`

## Windows Distribution

### Chocolatey

1. **Create package**:
   ```xml
   <?xml version="1.0" encoding="utf-8"?>
   <package xmlns="http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd">
     <metadata>
       <id>myapp</id>
       <version>1.0.0</version>
       <title>My App</title>
       <authors>Your Name</authors>
       <description>My awesome CLI tool</description>
       <projectUrl>https://github.com/user/myapp</projectUrl>
       <licenseUrl>https://github.com/user/myapp/blob/main/LICENSE</licenseUrl>
     </metadata>
     <files>
       <file src="tools\**" target="tools" />
     </files>
   </package>
   ```

2. **Create install script** (`tools/chocolateyinstall.ps1`):
   ```powershell
   $toolsDir = "$(Split-Path -parent $MyInvocation.MyCommand.Definition)"
   $url = "https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-pc-windows-msvc.zip"
   
   Install-ChocolateyZipPackage -PackageName "myapp" `
     -Url "$url" `
     -UnzipLocation "$toolsDir"
   ```

3. **Submit to Chocolatey**:
   - Create account at chocolatey.org
   - Submit package
   - Users install with `choco install myapp`

### Scoop

1. **Create manifest** (`bucket/myapp.json`):
   ```json
   {
     "version": "1.0.0",
     "description": "My awesome CLI tool",
     "homepage": "https://github.com/user/myapp",
     "license": "MIT",
     "url": "https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-pc-windows-msvc.zip",
     "hash": "sha256:abc123...",
     "bin": "myapp.exe"
   }
   ```

2. **Create bucket** (optional):
   ```bash
   mkdir scoop-bucket
   cd scoop-bucket
   git init
   mkdir bucket
   cp myapp.json bucket/
   ```

3. **Users install**:
   ```bash
   scoop bucket add myapp https://github.com/user/scoop-bucket
   scoop install myapp
   ```

### Windows Package Manager (winget)

1. **Create manifest**:
   ```yaml
   PackageIdentifier: User.MyApp
   PackageVersion: 1.0.0
   DisplayName: My App
   Publisher: Your Name
   License: MIT
   ShortDescription: My awesome CLI tool
   Installers:
     - Architecture: x64
       InstallerType: zip
       InstallerUrl: https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-pc-windows-msvc.zip
       InstallerSha256: abc123...
   ```

2. **Submit to winget-pkgs**:
   - Fork [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs)
   - Add manifest
   - Submit pull request

## Installation Script

Create `install.sh` for cross-platform installation:

```bash
#!/bin/bash

set -e

VERSION="1.0.0"
REPO="user/myapp"

# Detect OS and architecture
OS=$(uname -s)
ARCH=$(uname -m)

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64)
        BINARY="myapp-x86_64-unknown-linux-gnu"
        ;;
      aarch64)
        BINARY="myapp-aarch64-unknown-linux-gnu"
        ;;
      *)
        echo "Unsupported architecture: $ARCH"
        exit 1
        ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      x86_64)
        BINARY="myapp-x86_64-apple-darwin"
        ;;
      arm64)
        BINARY="myapp-aarch64-apple-darwin"
        ;;
      *)
        echo "Unsupported architecture: $ARCH"
        exit 1
        ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS"
    exit 1
    ;;
esac

# Download and install
INSTALL_DIR="${HOME}/.local/bin"
mkdir -p "$INSTALL_DIR"

URL="https://github.com/$REPO/releases/download/v$VERSION/$BINARY"
TEMP_FILE=$(mktemp)

echo "Downloading $BINARY..."
curl -fsSL "$URL" -o "$TEMP_FILE"

echo "Installing to $INSTALL_DIR/myapp..."
chmod +x "$TEMP_FILE"
mv "$TEMP_FILE" "$INSTALL_DIR/myapp"

echo "Installation complete!"
echo "Add $INSTALL_DIR to your PATH if not already done:"
echo "export PATH=\"\$PATH:$INSTALL_DIR\""
```

## Shell Completion

Provide shell completion for better UX:

### Bash Completion

Create `completions/myapp.bash`:

```bash
_myapp_completions() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    
    opts="--help --version subcommand1 subcommand2"
    
    COMPREPLY=( $(compgen -W "${opts}" -- ${cur}) )
}

complete -F _myapp_completions myapp
```

### Zsh Completion

Create `completions/_myapp`:

```zsh
#compdef myapp

_myapp() {
    local -a commands
    commands=(
        'subcommand1:Description of subcommand1'
        'subcommand2:Description of subcommand2'
    )
    
    _describe 'command' commands
}

_myapp
```

### Fish Completion

Create `completions/myapp.fish`:

```fish
complete -c myapp -f -n "__fish_use_subcommand_from_list subcommand1 subcommand2"
complete -c myapp -n "__fish_seen_subcommand_from subcommand1" -f
```

## Distribution Checklist

Before distributing:

- [ ] Binary builds for all platforms
- [ ] Tests pass on all platforms
- [ ] Documentation is complete
- [ ] Version is bumped
- [ ] Changelog is updated
- [ ] Git tag is created
- [ ] Checksums are generated
- [ ] Binaries are signed (optional)
- [ ] Shell completions are provided
- [ ] Installation instructions are clear
- [ ] Package managers are updated
- [ ] Release notes are written
- [ ] Users are notified

## Best Practices

1. **Support Multiple Channels**: Offer package managers and direct download
2. **Provide Checksums**: Help users verify downloads
3. **Sign Releases**: Use GPG signatures for security
4. **Document Installation**: Clear instructions for each platform
5. **Automate Updates**: Make updates easy for users
6. **Provide Completions**: Shell completion improves UX
7. **Test Packages**: Verify on target platforms
8. **Keep Binaries Small**: Strip symbols and optimize
9. **Version Clearly**: Include version in binary names
10. **Maintain Compatibility**: Support multiple OS versions

## Related Documentation

- **[Packaging and Distribution](packaging-distribution.md)** - Detailed packaging guide
- **[Release Automation](release-automation.md)** - Automated releases
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - Build automation

## Resources

- [Homebrew](https://brew.sh/)
- [Chocolatey](https://chocolatey.org/)
- [Scoop](https://scoop.sh/)
- [AUR](https://aur.archlinux.org/)
- [Copr](https://copr.fedorainfracloud.org/)
- [Windows Package Manager](https://github.com/microsoft/winget-cli)
- [Rust CLI Book](https://rust-cli.github.io/book/)

