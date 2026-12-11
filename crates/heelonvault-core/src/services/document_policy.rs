//! Import policy for secure documents.
//!
//! A document secret stores the file content, encrypted with the vault key. Before a file is
//! read into the vault it goes through this policy, which rejects what could harm the user or
//! the application stack once stored and later exported:
//!
//! - executables, installers, libraries and scripts, by extension (the last one, so
//!   `invoice.pdf.exe` is refused) and by content signature (`MZ`, ELF, Mach-O, shebang…),
//!   so a renamed executable is refused too;
//! - macro-enabled Office formats, shortcuts and mountable disk images;
//! - names with bidirectional control characters (the right-to-left override trick that
//!   makes `invoice<U+202E>fdp.exe` display as `invoiceexe.pdf`) or other control characters;
//! - empty files, anything that is not a regular file and files above
//!   [`MAX_DOCUMENT_BYTES`], to keep the database and every list load reasonable.
//!
//! Every other file type is accepted. The rules do not depend on the running platform: a vault
//! and its backups move between Linux and Windows.

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroizing;

use crate::errors::AppError;

/// Largest document accepted in a vault (10 MiB).
pub const MAX_DOCUMENT_BYTES: u64 = 10 * 1024 * 1024;

/// Metadata key holding the imported file name.
pub const METADATA_NAME: &str = "document_name";
/// Metadata key holding the imported file size in bytes.
pub const METADATA_SIZE: &str = "document_size";
/// Metadata key holding the MIME type of the document.
pub const METADATA_MIME: &str = "document_mime";
/// Metadata key telling where the document content lives.
pub const METADATA_STORAGE: &str = "document_storage";
/// [`METADATA_STORAGE`] value of a document whose content is encrypted in the vault. Older
/// document secrets have no such key: their encrypted value is only a file path.
pub const STORAGE_EMBEDDED: &str = "embedded";

/// Whether document metadata describes content encrypted in the vault (not only a path).
pub fn is_embedded(metadata: &serde_json::Value) -> bool {
    metadata
        .get(METADATA_STORAGE)
        .and_then(serde_json::Value::as_str)
        == Some(STORAGE_EMBEDDED)
}

/// Bytes read from the start of a file to check its signature.
const SIGNATURE_LEN: usize = 16;

/// Extensions refused whatever the content (lowercase, without the dot).
const BLOCKED_EXTENSIONS: &[&str] = &[
    // Windows executables, installers, libraries and control panel items.
    "exe",
    "com",
    "scr",
    "pif",
    "cpl",
    "msi",
    "msp",
    "mst",
    "msc",
    "msix",
    "msixbundle",
    "appx",
    "appxbundle",
    "appref-ms",
    "application",
    "gadget",
    "dll",
    "sys",
    "drv",
    "ocx",
    "xll",
    // Windows scripts, shortcuts and system files.
    "bat",
    "cmd",
    "ps1",
    "psm1",
    "psd1",
    "ps1xml",
    "psc1",
    "vb",
    "vbs",
    "vbe",
    "js",
    "jse",
    "ws",
    "wsf",
    "wsc",
    "wsh",
    "sct",
    "hta",
    "chm",
    "lnk",
    "url",
    "scf",
    "inf",
    "reg",
    "settingcontent-ms",
    // Macro-enabled Office documents and add-ins.
    "docm",
    "dotm",
    "xlsm",
    "xltm",
    "xlsb",
    "xlam",
    "pptm",
    "potm",
    "ppsm",
    "ppam",
    "sldm",
    // Mountable disk images (they bypass download protections once mounted).
    "iso",
    "img",
    "vhd",
    "vhdx",
    // Linux executables, packages, launchers and shell scripts.
    "sh",
    "bash",
    "zsh",
    "ksh",
    "csh",
    "fish",
    "run",
    "bin",
    "elf",
    "so",
    "ko",
    "appimage",
    "deb",
    "rpm",
    "snap",
    "flatpak",
    "flatpakref",
    "desktop",
    // macOS bundles and scripts (refused so a vault stays safe on every platform).
    "app",
    "pkg",
    "dmg",
    "command",
    "scpt",
    "workflow",
    // Interpreted scripts and bytecode.
    "py",
    "pyc",
    "pyo",
    "pyw",
    "pl",
    "pm",
    "rb",
    "php",
    "phar",
    "lua",
    "tcl",
    "jar",
    "jnlp",
    "class",
    "apk",
    "dex",
];

/// Why a file cannot become a secure document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentRejection {
    /// The file is empty.
    Empty,
    /// The file is larger than [`MAX_DOCUMENT_BYTES`].
    TooLarge,
    /// The path does not name a regular file (folder, device, pipe…).
    NotAFile,
    /// The file name has no usable name or contains control characters.
    InvalidName,
    /// The extension names an executable, a script or another dangerous type.
    BlockedExtension,
    /// The content starts like an executable or a script, whatever the extension.
    ExecutableContent,
}

impl fmt::Display for DocumentRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the document is empty"),
            Self::TooLarge => write!(f, "the document exceeds the size limit"),
            Self::NotAFile => write!(f, "the path is not a regular file"),
            Self::InvalidName => write!(f, "the document name is invalid"),
            Self::BlockedExtension => write!(f, "this file type is not allowed"),
            Self::ExecutableContent => write!(f, "the document content is executable"),
        }
    }
}

impl From<DocumentRejection> for AppError {
    fn from(reason: DocumentRejection) -> Self {
        AppError::DocumentRejected(reason)
    }
}

/// A file read into memory and accepted by the policy.
#[derive(Debug)]
pub struct ImportedDocument {
    /// File name without its folder.
    pub file_name: String,
    /// Size in bytes.
    pub size: u64,
    /// File content; it is encrypted before it reaches the database.
    pub content: SecretBox<Vec<u8>>,
}

/// What can be shown about a file before it is imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSummary {
    /// File name without its folder.
    pub file_name: String,
    /// Size in bytes.
    pub size: u64,
}

/// Checks a file name: control characters and dangerous extensions are refused.
pub fn check_name(file_name: &str) -> Result<(), DocumentRejection> {
    if file_name.chars().any(is_forbidden_name_char) {
        return Err(DocumentRejection::InvalidName);
    }
    // Windows ignores trailing dots and spaces: `run.exe. ` opens as `run.exe`.
    let effective = file_name.trim_end_matches(['.', ' ']);
    if effective.is_empty() {
        return Err(DocumentRejection::InvalidName);
    }
    let Some((_, extension)) = effective.rsplit_once('.') else {
        return Ok(());
    };
    let extension = extension.to_ascii_lowercase();
    if BLOCKED_EXTENSIONS.contains(&extension.as_str()) {
        return Err(DocumentRejection::BlockedExtension);
    }
    Ok(())
}

/// Checks a document content: size limits and executable or script signatures.
pub fn check_content(content: &[u8]) -> Result<(), DocumentRejection> {
    if content.is_empty() {
        return Err(DocumentRejection::Empty);
    }
    if u64::try_from(content.len()).map_or(true, |len| len > MAX_DOCUMENT_BYTES) {
        return Err(DocumentRejection::TooLarge);
    }
    check_signature(content)
}

/// Checks both the name and the content of a document.
pub fn check_document(file_name: &str, content: &[u8]) -> Result<(), DocumentRejection> {
    check_name(file_name)?;
    check_content(content)
}

/// Checks a file before import without reading it whole: name, type, size and signature.
pub fn inspect_file(path: &Path) -> Result<DocumentSummary, AppError> {
    let file_name = file_name_of(path)?;
    check_name(&file_name)?;
    let (mut file, size) = open_regular_file(path)?;
    let mut head = Vec::with_capacity(SIGNATURE_LEN);
    file.by_ref()
        .take(SIGNATURE_LEN as u64)
        .read_to_end(&mut head)?;
    check_signature(&head)?;
    Ok(DocumentSummary { file_name, size })
}

/// Reads a file into memory after checking it against the policy.
///
/// The size is checked before reading and enforced while reading, so a file that grows in the
/// meantime cannot exceed [`MAX_DOCUMENT_BYTES`]; the content is checked again once read.
pub fn read_file(path: &Path) -> Result<ImportedDocument, AppError> {
    let file_name = file_name_of(path)?;
    check_name(&file_name)?;
    let (file, size) = open_regular_file(path)?;
    let capacity = usize::try_from(size).map_err(|_| DocumentRejection::TooLarge)?;
    // Sized up front so the buffer is not reallocated (and copied) while reading; a partial
    // read is wiped when the guard drops on error.
    let mut buffer = Zeroizing::new(Vec::with_capacity(capacity.saturating_add(1)));
    file.take(MAX_DOCUMENT_BYTES + 1).read_to_end(&mut buffer)?;
    let content = SecretBox::new(Box::new(std::mem::take(&mut *buffer)));
    check_content(content.expose_secret())?;
    let size =
        u64::try_from(content.expose_secret().len()).map_err(|_| DocumentRejection::TooLarge)?;
    Ok(ImportedDocument {
        file_name,
        size,
        content,
    })
}

fn file_name_of(path: &Path) -> Result<String, DocumentRejection> {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .ok_or(DocumentRejection::InvalidName)
}

fn open_regular_file(path: &Path) -> Result<(File, u64), AppError> {
    // Check the type before opening: opening a FIFO would block.
    if !std::fs::metadata(path)?.is_file() {
        return Err(DocumentRejection::NotAFile.into());
    }
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(DocumentRejection::NotAFile.into());
    }
    let size = metadata.len();
    if size == 0 {
        return Err(DocumentRejection::Empty.into());
    }
    if size > MAX_DOCUMENT_BYTES {
        return Err(DocumentRejection::TooLarge.into());
    }
    Ok((file, size))
}

fn is_forbidden_name_char(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

fn check_signature(head: &[u8]) -> Result<(), DocumentRejection> {
    const SIGNATURES: &[&[u8]] = &[
        b"MZ",                               // Windows PE / DOS executable
        b"\x7fELF",                          // Linux / Unix executable or library
        b"#!",                               // script with an interpreter line
        b"\xfe\xed\xfa\xce",                 // Mach-O 32-bit
        b"\xce\xfa\xed\xfe",                 // Mach-O 32-bit, little endian
        b"\xfe\xed\xfa\xcf",                 // Mach-O 64-bit
        b"\xcf\xfa\xed\xfe",                 // Mach-O 64-bit, little endian
        b"\xca\xfe\xba\xbe",                 // Mach-O universal binary / Java class
        b"dex\n",                            // Android bytecode
        b"\x4c\x00\x00\x00\x01\x14\x02\x00", // Windows shortcut (.lnk)
    ];
    if SIGNATURES
        .iter()
        .any(|signature| head.starts_with(signature))
    {
        return Err(DocumentRejection::ExecutableContent);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_common_documents() {
        for name in [
            "contrat.pdf",
            "Scan 2026.JPG",
            "notes.txt",
            "budget.xlsx",
            "rapport.docx",
            "archive.zip",
            "README",
            "clé.ssh.pub",
            "photo.png",
        ] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
        assert_eq!(check_content(b"%PDF-1.7\n"), Ok(()));
        assert_eq!(check_content(b"Mz is not MZ"), Ok(()));
    }

    #[test]
    fn refuses_dangerous_names() {
        for name in [
            "setup.exe",
            "SETUP.EXE",
            "facture.pdf.exe",
            "run.exe.",
            "run.exe . ",
            "install.sh",
            "deploy.ps1",
            "macro.docm",
            "budget.xlsm",
            "shortcut.lnk",
            "disk.iso",
            "tool.AppImage",
            "launcher.desktop",
            "script.py",
            "lib.dll",
            "app.dmg",
        ] {
            assert_eq!(
                check_name(name),
                Err(DocumentRejection::BlockedExtension),
                "{name}"
            );
        }
        for name in [
            "",
            "...",
            "invoice\u{202E}fdp.exe",
            "a\nb.pdf",
            "x\u{2067}.pdf",
        ] {
            assert_eq!(
                check_name(name),
                Err(DocumentRejection::InvalidName),
                "{name:?}"
            );
        }
    }

    #[test]
    fn refuses_executable_content_whatever_the_name() {
        for content in [
            &b"MZ\x90\x00"[..],
            b"\x7fELF\x02\x01",
            b"#!/bin/sh\nrm -rf ~\n",
            b"\xcf\xfa\xed\xfe\x07",
            b"\xca\xfe\xba\xbe",
            b"\x4c\x00\x00\x00\x01\x14\x02\x00\x00",
        ] {
            assert_eq!(
                check_document("report.pdf", content),
                Err(DocumentRejection::ExecutableContent)
            );
        }
    }

    #[test]
    fn enforces_size_limits() {
        assert_eq!(check_content(b""), Err(DocumentRejection::Empty));
        let limit = usize::try_from(MAX_DOCUMENT_BYTES).unwrap_or(usize::MAX);
        assert_eq!(check_content(&vec![b'a'; limit]), Ok(()));
        assert_eq!(
            check_content(&vec![b'a'; limit + 1]),
            Err(DocumentRejection::TooLarge)
        );
    }

    #[test]
    fn reads_and_inspects_files() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let document = dir.path().join("contrat.pdf");
        std::fs::write(&document, b"%PDF-1.7 synthetic")?;
        let summary = inspect_file(&document)?;
        assert_eq!(summary.file_name, "contrat.pdf");
        assert_eq!(summary.size, 18);
        let imported = read_file(&document)?;
        assert_eq!(imported.size, 18);
        assert_eq!(
            imported.content.expose_secret().as_slice(),
            b"%PDF-1.7 synthetic"
        );

        let renamed = dir.path().join("photo.jpg");
        std::fs::write(&renamed, b"MZ\x90\x00synthetic")?;
        assert!(matches!(
            read_file(&renamed),
            Err(AppError::DocumentRejected(
                DocumentRejection::ExecutableContent
            ))
        ));
        assert!(matches!(
            inspect_file(&renamed),
            Err(AppError::DocumentRejected(
                DocumentRejection::ExecutableContent
            ))
        ));

        let empty = dir.path().join("vide.txt");
        std::fs::write(&empty, b"")?;
        assert!(matches!(
            read_file(&empty),
            Err(AppError::DocumentRejected(DocumentRejection::Empty))
        ));
        assert!(matches!(
            read_file(dir.path()),
            Err(AppError::DocumentRejected(
                DocumentRejection::NotAFile | DocumentRejection::InvalidName
            ))
        ));
        let folder = dir.path().join("dossier.pdf");
        std::fs::create_dir(&folder)?;
        assert!(matches!(
            inspect_file(&folder),
            Err(AppError::DocumentRejected(DocumentRejection::NotAFile))
        ));
        Ok(())
    }
}
