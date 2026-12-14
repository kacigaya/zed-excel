use std::fs;
use zed_extension_api::{
    self as zed, settings::ContextServerSettings, Command, ContextServerId, Project, Result,
};

const REPO: &str = "kacigaya/zed-excel";
const BINARY: &str = "zed-excel-server";

struct ExcelExtension {
    cached_binary: Option<String>,
}

impl ExcelExtension {
    fn server_binary(&mut self) -> Result<String> {
        if let Some(path) = &self.cached_binary {
            if fs::metadata(path).is_ok_and(|stat| stat.is_file()) {
                return Ok(path.clone());
            }
        }

        let (os, arch) = zed::current_platform();
        let target = match (os, arch) {
            (zed::Os::Mac, zed::Architecture::Aarch64) => "aarch64-apple-darwin",
            (zed::Os::Mac, zed::Architecture::X8664) => "x86_64-apple-darwin",
            (zed::Os::Linux, zed::Architecture::Aarch64) => "aarch64-unknown-linux-gnu",
            (zed::Os::Linux, zed::Architecture::X8664) => "x86_64-unknown-linux-gnu",
            (zed::Os::Windows, zed::Architecture::X8664) => "x86_64-pc-windows-msvc",
            _ => return Err(format!("{BINARY} has no build for {os:?} {arch:?}")),
        };
        let (extension, file_type, exe) = match os {
            zed::Os::Windows => ("zip", zed::DownloadedFileType::Zip, ".exe"),
            _ => ("tar.gz", zed::DownloadedFileType::GzipTar, ""),
        };

        let release = zed::latest_github_release(
            REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let asset_name = format!("{BINARY}-{target}.{extension}");
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| format!("release {} has no asset {asset_name}", release.version))?;

        let version_dir = format!("{BINARY}-{}", release.version);
        let binary_path = format!("{version_dir}/{BINARY}{exe}");
        if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
            zed::download_file(&asset.download_url, &version_dir, file_type)?;
            zed::make_file_executable(&binary_path)?;
            for entry in fs::read_dir(".").map_err(|e| e.to_string())?.flatten() {
                if entry.file_name().to_string_lossy() != version_dir
                    && entry.file_name().to_string_lossy().starts_with(BINARY)
                {
                    fs::remove_dir_all(entry.path()).ok();
                }
            }
        }

        self.cached_binary = Some(binary_path.clone());
        Ok(binary_path)
    }
}

impl zed::Extension for ExcelExtension {
    fn new() -> Self {
        Self {
            cached_binary: None,
        }
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let settings = ContextServerSettings::for_project(context_server_id.as_ref(), project)?;
        let custom = settings.command.unwrap_or(zed::settings::CommandSettings {
            path: None,
            arguments: None,
            env: None,
        });
        let command = match custom.path {
            Some(path) => path,
            None => {
                let relative = self.server_binary()?;
                std::env::current_dir()
                    .map_err(|e| e.to_string())?
                    .join(relative)
                    .to_string_lossy()
                    .into_owned()
            }
        };
        Ok(Command {
            command,
            args: custom.arguments.unwrap_or_default(),
            env: custom.env.unwrap_or_default().into_iter().collect(),
        })
    }
}

zed::register_extension!(ExcelExtension);
