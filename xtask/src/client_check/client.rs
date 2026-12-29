//! The client of Mojang: its files, downloaded once and checked by SHA-1, and its
//! process.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::display::{Display, Running};

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const ASSETS: &str = "https://resources.download.minecraft.net";

/// Keeps the client's first screens away, and its chat out of the pictures.
const OPTIONS: &str = "onboardAccessibility:false\nskipMultiplayerWarning:true\n\
    tutorialStep:none\npauseOnLostFocus:false\nrenderDistance:10\nchatVisibility:2\n\
    soundCategory_master:0.0\nnarrator:0\n";

pub(super) struct Client {
    folder: PathBuf,
    jars: Vec<PathBuf>,
    main_class: String,
    asset_index: String,
    version: String,
}

/// A file of the client, where it goes and what it must be.
struct Download {
    url: String,
    path: PathBuf,
    sha1: String,
}

impl Client {
    /// Downloads into `folder` what is not there yet of the client of `version`.
    pub(super) fn fetch(folder: &Path, version: &str) -> Result<Self> {
        let manifest = json(MANIFEST, &folder.join("manifest.json"))?;
        let entry = manifest["versions"]
            .as_array()
            .and_then(|all| all.iter().find(|v| v["id"] == version))
            .with_context(|| format!("Mojang lists no version {version}"))?;
        let meta = json(
            text(&entry["url"])?,
            &folder.join(format!("{version}.json")),
        )?;
        let mut downloads = vec![download(
            &meta["downloads"]["client"],
            folder,
            "client.jar",
        )?];
        for library in meta["libraries"].as_array().context("no libraries")? {
            if for_linux(library) {
                let artifact = &library["downloads"]["artifact"];
                let path = format!("libraries/{}", text(&artifact["path"])?);
                downloads.push(download(artifact, folder, &path)?);
            }
        }
        let jars = downloads.iter().map(|d| d.path.clone()).collect();
        let asset_index = text(&meta["assetIndex"]["id"])?.to_owned();
        let index_path = folder.join(format!("assets/indexes/{asset_index}.json"));
        let index = json(text(&meta["assetIndex"]["url"])?, &index_path)?;
        for object in index["objects"].as_object().context("no assets")?.values() {
            let sha1 = text(&object["hash"])?.to_owned();
            let name = format!("{}/{sha1}", sha1.get(..2).context("a short hash")?);
            downloads.push(Download {
                url: format!("{ASSETS}/{name}"),
                path: folder.join("assets/objects").join(&name),
                sha1,
            });
        }
        fetch_missing(folder, &downloads)?;
        Ok(Self {
            folder: folder.to_owned(),
            jars,
            main_class: text(&meta["mainClass"])?.to_owned(),
            asset_index,
            version: version.to_owned(),
        })
    }

    /// Starts the client on `display` and has it join the instance on `port`.
    pub(super) fn join(
        &self,
        java: &str,
        display: &Display,
        port: u16,
        run: &Path,
    ) -> Result<Running> {
        let game = run.join("game");
        fs::create_dir_all(&game)?;
        fs::write(game.join("options.txt"), OPTIONS)?;
        let natives = self.folder.join("natives");
        fs::create_dir_all(&natives)?;
        let classpath = std::env::join_paths(&self.jars)?;
        let natives = natives.display();
        let log = File::create(run.join("client.log"))?;
        let child: Child = Command::new(java)
            .current_dir(&game)
            .env("DISPLAY", display.name())
            .env("XDG_RUNTIME_DIR", display.runtime_dir())
            .args(["-Xmx2G", "--enable-native-access=ALL-UNNAMED"])
            // The client passes over a software renderer unless it is told not to.
            .arg("-Drenderpearl.vulkan.allowcpudevice=true")
            .arg(format!("-Djava.library.path={natives}"))
            .arg(format!("-Djna.tmpdir={natives}"))
            .arg(format!(
                "-Dorg.lwjgl.system.SharedLibraryExtractPath={natives}"
            ))
            .arg("-cp")
            .arg(classpath)
            .arg(&self.main_class)
            .args(["--username", super::instance::PLAYER])
            .args(["--version", &self.version, "--versionType", "release"])
            .args(["--accessToken", "0", "--width", "1280", "--height", "720"])
            .arg("--gameDir")
            .arg(&game)
            .arg("--assetsDir")
            .arg(self.folder.join("assets"))
            .args(["--assetIndex", &self.asset_index])
            .args(["--quickPlayMultiplayer", &format!("127.0.0.1:{port}")])
            .stdout(log.try_clone()?)
            .stderr(Stdio::from(log))
            .spawn()
            .with_context(|| format!("running {java}"))?;
        Ok(Running::new(child))
    }
}

fn text(value: &Value) -> Result<&str> {
    value.as_str().context("a text is missing in Mojang's JSON")
}

/// Whether the rules of a library of the version file allow it on Linux.
fn for_linux(library: &Value) -> bool {
    library["rules"].as_array().is_none_or(|rules| {
        rules.iter().any(|rule| {
            rule["action"] == "allow" && rule["os"]["name"].as_str().unwrap_or("linux") == "linux"
        })
    })
}

fn download(artifact: &Value, folder: &Path, path: &str) -> Result<Download> {
    Ok(Download {
        url: text(&artifact["url"])?.to_owned(),
        path: folder.join(path),
        sha1: text(&artifact["sha1"])?.to_owned(),
    })
}

fn curl() -> Command {
    let mut curl = Command::new("curl");
    curl.args(["-sSfL", "--user-agent", "client-check", "--create-dirs"]);
    curl
}

fn json(url: &str, path: &Path) -> Result<Value> {
    let status = curl().arg("-o").arg(path).arg(url).status()?;
    ensure!(status.success(), "downloading {url} failed");
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}

/// Downloads the files that are not there, many at once, then checks every file.
fn fetch_missing(folder: &Path, downloads: &[Download]) -> Result<()> {
    let mut wanted = String::new();
    let mut sums = String::new();
    for Download { url, path, sha1 } in downloads {
        let path = path.display();
        if !Path::new(&path.to_string()).exists() {
            writeln!(wanted, "url = \"{url}\"\noutput = \"{path}\"")?;
        }
        writeln!(sums, "{sha1}  {path}")?;
    }
    if !wanted.is_empty() {
        let list = folder.join("downloads.txt");
        fs::write(&list, wanted)?;
        let status = curl().args(["--parallel", "-K"]).arg(&list).status()?;
        ensure!(status.success(), "downloading the client failed");
    }
    let list = folder.join("sha1sums.txt");
    fs::write(&list, sums)?;
    let status = Command::new("sha1sum")
        .args(["--check", "--quiet"])
        .arg(&list)
        .status()
        .context("running sha1sum")?;
    ensure!(
        status.success(),
        "a file of the client is not what Mojang published; remove {}",
        folder.display()
    );
    Ok(())
}
