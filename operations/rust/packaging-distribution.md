# Packaging and Distribution

## Overview

This guide covers creating installers and distributing Rust binaries across Linux, macOS, and Windows platforms. It includes package manager integration, binary hosting, and installation methods.

## Distribution Methods

### 1. Direct Binary Distribution

Simplest approach: distribute pre-compiled binaries.

**Advantages**:
- No dependencies required
- Fast installation
- Works offline

**Disadvantages**:
- Must build for each platform
- Users must manage updates
- Larger download sizes

**Platforms**:
- GitHub Releases
- Custom web server
- Package repositories

### 2. Package Managers

Distribute through platform-specific package managers.

**Advantages**:
- Automatic updates
- Dependency management
- Familiar to users

**Disadvantages**:
- Platform-specific setup
- Approval process
- Maintenance overhead

**Platforms**:
- Linux: apt, yum, pacman
- macOS: Homebrew
- Windows: Chocolatey, Scoop

### 3. Language Package Manager

Distribute through Rust's package manager.

**Advantages**:
- Easy for Rust developers
- Automatic updates
- Version management

**Disadvantages**:
- Only for Rust developers
- Requires Rust toolchain

**Platform**: crates.io

## Linux Packaging

### Debian/Ubuntu (.deb)

#### Using cargo-deb

Install:
```bash
cargo install cargo-deb
```

Configure in `Cargo.toml`:

```toml
[package.metadata.deb]
maintainer = "Your Name <you@example.com>"
copyright = "2024, Your Name"
license-file = ["LICENSE", "4"]
extended-description = "A longer description of the package"
depends = "$auto"
assets = [
    ["target/release/myapp", "usr/bin/", "755"],
    ["README.md", "usr/share/doc/myapp/", "644"],
]
```

Build:
```bash
cargo deb
```

Output: `target/debian/myapp_1.0.0_amd64.deb`

#### Manual Creation

Create `debian/` directory:

```
debian/
├── control
├── changelog
├── copyright
└── rules
```

`debian/control`:
```
Package: myapp
Version: 1.0.0
Architecture: amd64
Maintainer: Your Name <you@example.com>
Description: My application
 A longer description of the application
```

Build:
```bash
dpkg-deb --build debian myapp_1.0.0_amd64.deb
```

### Red Hat/Fedora (.rpm)

#### Using cargo-rpm

Install:
```bash
cargo install cargo-rpm
```

Configure in `Cargo.toml`:

```toml
[package.metadata.rpm]
package = "myapp"
summary = "My application"
description = "A longer description"
license = "MIT"
```

Build:
```bash
cargo rpm build --release
```

#### Manual Creation

Create `.spec` file:

```spec
Name:           myapp
Version:        1.0.0
Release:        1%{?dist}
Summary:        My application
License:        MIT

%description
A longer description of the application

%files
/usr/bin/myapp

%prep
%setup -q

%build
cargo build --release

%install
install -Dm755 target/release/myapp %{buildroot}/usr/bin/myapp
```

Build:
```bash
rpmbuild -ba myapp.spec
```

### Arch Linux (PKGBUILD)

Create `PKGBUILD`:

```bash
pkgname=myapp
pkgver=1.0.0
pkgrel=1
pkgdesc="My application"
arch=('x86_64')
url="https://github.com/user/myapp"
license=('MIT')
depends=()
makedepends=('rust')

build() {
    cd "$pkgname-$pkgver"
    cargo build --release
}

package() {
    cd "$pkgname-$pkgver"
    install -Dm755 target/release/myapp "$pkgdir/usr/bin/myapp"
}
```

Build:
```bash
makepkg -si
```

## macOS Packaging

### Homebrew

Create formula in `Formula/myapp.rb`:

```ruby
class Myapp < Formula
  desc "My application"
  homepage "https://github.com/user/myapp"
  url "https://github.com/user/myapp/archive/v1.0.0.tar.gz"
  sha256 "abc123..."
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

Submit to Homebrew:
```bash
brew tap user/myapp
brew install myapp
```

### DMG (Disk Image)

Create DMG for distribution:

```bash
# Create temporary directory
mkdir -p dmg/myapp

# Copy binary
cp target/release/myapp dmg/myapp/

# Create DMG
hdiutil create -volname "myapp" -srcfolder dmg -ov -format UDZO myapp.dmg
```

## Windows Packaging

### Direct Binary

Simplest approach: distribute `.exe` directly.

```bash
# Build for Windows
cargo build --release --target x86_64-pc-windows-msvc

# Output: target/x86_64-pc-windows-msvc/release/myapp.exe
```

### Chocolatey

Create package:

```xml
<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd">
  <metadata>
    <id>myapp</id>
    <version>1.0.0</version>
    <title>My Application</title>
    <authors>Your Name</authors>
    <description>My application description</description>
    <projectUrl>https://github.com/user/myapp</projectUrl>
    <licenseUrl>https://github.com/user/myapp/blob/main/LICENSE</licenseUrl>
  </metadata>
  <files>
    <file src="tools\**" target="tools" />
  </files>
</package>
```

Create `tools/chocolateyinstall.ps1`:

```powershell
$toolsDir = "$(Split-Path -parent $MyInvocation.MyCommand.Definition)"
$url = "https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-pc-windows-msvc.zip"

Install-ChocolateyZipPackage -PackageName "myapp" `
  -Url "$url" `
  -UnzipLocation "$toolsDir"
```

### Scoop

Create manifest in `bucket/myapp.json`:

```json
{
  "version": "1.0.0",
  "description": "My application",
  "homepage": "https://github.com/user/myapp",
  "license": "MIT",
  "url": "https://github.com/user/myapp/releases/download/v1.0.0/myapp-x86_64-pc-windows-msvc.zip",
  "hash": "sha256:abc123...",
  "bin": "myapp.exe"
}
```

### MSI Installer (WiX)

Create `myapp.wxs`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
  <Product Id="*" Name="My Application" Language="1033" Version="1.0.0.0">
    <Package InstallerVersion="200" Compressed="yes" />
    <Media Id="1" Cabinet="myapp.cab" EmbedCab="yes" />
    
    <Directory Id="TARGETDIR" Name="SourceDir">
      <Directory Id="ProgramFilesFolder">
        <Directory Id="INSTALLFOLDER" Name="myapp" />
      </Directory>
    </Directory>
    
    <Feature Id="ProductFeature" Title="My Application" Level="1">
      <ComponentRef Id="MainExecutable" />
    </Feature>
  </Product>
</Wix>
```

Build:
```bash
candle.exe myapp.wxs
light.exe myapp.wixobj -out myapp.msi
```

## Binary Hosting

### GitHub Releases

Upload binaries to GitHub Releases:

```bash
# Create release
gh release create v1.0.0 --title "Release 1.0.0"

# Upload binaries
gh release upload v1.0.0 target/release/myapp-linux-x86_64
gh release upload v1.0.0 target/release/myapp-macos-x86_64
gh release upload v1.0.0 target/release/myapp-windows-x86_64.exe
```

### crates.io

Publish to Rust package registry:

```bash
# Login
cargo login

# Publish
cargo publish
```

### Custom Server

Host binaries on your own server:

```bash
# Create directory structure
mkdir -p releases/v1.0.0

# Copy binaries
cp target/release/myapp releases/v1.0.0/myapp-linux-x86_64
cp target/release/myapp releases/v1.0.0/myapp-macos-x86_64
cp target/release/myapp.exe releases/v1.0.0/myapp-windows-x86_64.exe

# Generate checksums
sha256sum releases/v1.0.0/* > releases/v1.0.0/SHA256SUMS

# Upload to server
rsync -av releases/ user@server:/var/www/releases/
```

## Installation Methods

### cargo install

For Rust developers:

```bash
cargo install myapp
```

Requires `Cargo.toml`:
```toml
[[bin]]
name = "myapp"
path = "src/main.rs"
```

### Package Manager

Platform-specific installation:

```bash
# Linux (apt)
sudo apt install myapp

# Linux (yum)
sudo yum install myapp

# macOS (Homebrew)
brew install myapp

# Windows (Chocolatey)
choco install myapp

# Windows (Scoop)
scoop install myapp
```

### Direct Download

Download and run:

```bash
# Linux/macOS
curl -L https://github.com/user/myapp/releases/download/v1.0.0/myapp-linux-x86_64 -o myapp
chmod +x myapp
./myapp

# Windows
# Download from GitHub Releases and run
```

### Installation Script

Create `install.sh`:

```bash
#!/bin/bash

VERSION="1.0.0"
OS=$(uname -s)
ARCH=$(uname -m)

case "$OS" in
  Linux)
    BINARY="myapp-linux-$ARCH"
    ;;
  Darwin)
    BINARY="myapp-macos-$ARCH"
    ;;
  *)
    echo "Unsupported OS: $OS"
    exit 1
    ;;
esac

URL="https://github.com/user/myapp/releases/download/v$VERSION/$BINARY"
INSTALL_DIR="${HOME}/.local/bin"

mkdir -p "$INSTALL_DIR"
curl -L "$URL" -o "$INSTALL_DIR/myapp"
chmod +x "$INSTALL_DIR/myapp"

echo "Installed myapp to $INSTALL_DIR/myapp"
```

## Security

### Checksums

Provide checksums for verification:

```bash
# Generate checksums
sha256sum target/release/myapp-* > SHA256SUMS

# Verify download
sha256sum -c SHA256SUMS
```

### Signatures

Sign releases with GPG:

```bash
# Sign binary
gpg --detach-sign target/release/myapp

# Verify signature
gpg --verify myapp.sig myapp
```

### HTTPS

Always use HTTPS for downloads:

```bash
# Good
https://github.com/user/myapp/releases/download/v1.0.0/myapp

# Bad
http://example.com/myapp
```

## Multi-Platform Build Script

```bash
#!/bin/bash

VERSION="1.0.0"
TARGETS=(
    "x86_64-unknown-linux-gnu"
    "aarch64-unknown-linux-gnu"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
    "x86_64-pc-windows-gnu"
)

mkdir -p releases/$VERSION

for target in "${TARGETS[@]}"; do
    echo "Building for $target..."
    cargo build --target "$target" --release
    
    if [ "$target" = "x86_64-pc-windows-gnu" ]; then
        cp "target/$target/release/myapp.exe" "releases/$VERSION/myapp-$target.exe"
    else
        cp "target/$target/release/myapp" "releases/$VERSION/myapp-$target"
    fi
done

# Generate checksums
cd releases/$VERSION
sha256sum * > SHA256SUMS
cd ../..

echo "Releases ready in releases/$VERSION/"
```

## Best Practices

1. **Provide Multiple Formats**: Offer binaries, packages, and source
2. **Sign Releases**: Use GPG signatures for security
3. **Provide Checksums**: Help users verify downloads
4. **Document Installation**: Clear instructions for each platform
5. **Test Packages**: Verify packages work on target platforms
6. **Support Multiple Architectures**: Build for x86_64 and ARM64
7. **Keep Binaries Small**: Strip symbols and optimize
8. **Automate Packaging**: Use CI/CD for consistent builds
9. **Version Clearly**: Include version in binary names
10. **Maintain Compatibility**: Support multiple OS versions

## Related Documentation

- **[Versioning Strategies](versioning-strategies.md)** - Version management
- **[Release Automation](release-automation.md)** - Automated releases
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - Build automation

## Resources

- [Rust CLI Book: Packaging](https://rust-cli.github.io/book/tutorial/packaging.html)
- [cargo-deb](https://github.com/kornelski/cargo-deb)
- [cargo-rpm](https://github.com/cat-in-136/cargo-rpm)
- [Homebrew](https://brew.sh/)
- [Chocolatey](https://chocolatey.org/)
- [Scoop](https://scoop.sh/)
- [WiX Toolset](https://wixtoolset.org/)

