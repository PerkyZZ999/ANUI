//! QML adapter: a C++ harness from `adapters/qml` loads the application's entry file.

use super::process::Job;
use super::*;
use crate::project::anui_home;

fn entry(project: &Project) -> &str {
    project.config.app.entry.as_deref().unwrap_or("Main.qml")
}

pub fn commands(project: &Project) -> Vec<String> {
    vec![
        "cmake --build adapters/qml/build".into(),
        format!("adapters/qml/build/anui-qml-harness <request> ({})", entry(project)),
    ]
}

pub fn build(project: &Project, dir: &Path) -> Result<PathBuf> {
    let app = project.root.join(entry(project));
    if !app.is_file() {
        return Err(Diagnostic::new("project.entry", "the QML entry file does not exist")
            .subject(entry(project))
            .fix("set `app.entry` in anui.json")
            .into());
    }
    build_harness(dir)?;
    Ok(app)
}

/// Compile the harness if needed. A finished build costs a few milliseconds.
pub fn build_harness(log_dir: &Path) -> Result<PathBuf> {
    let source = anui_home()?.join("adapters/qml");
    let out = source.join("build");
    if !out.join("CMakeCache.txt").is_file() {
        Job::new("cmake", &source, log_dir.join("configure.log"))
            .args(["-S", ".", "-B", "build", "-DCMAKE_BUILD_TYPE=Release"])
            .timeout(120)
            .run()?;
    }
    Job::new("cmake", &source, log_dir.join("build.log")).args(["--build", "build"]).timeout(300).run()?;
    Ok(out.join("anui-qml-harness"))
}

pub fn drive(project: &Project, app: &Path, scenario: &Scenario, dir: &Path) -> Result<Session> {
    let harness = anui_home()?.join("adapters/qml/build/anui-qml-harness");
    let request = write_request(dir, app, scenario, false)?;
    let peak = Job::new(harness, &project.root, dir.join("driver.log"))
        .args([request])
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QT_QUICK_BACKEND", "software")
        .env("QT_QUICK_CONTROLS_STYLE", "Basic")
        .env("QT_SCALE_FACTOR", "1")
        .env("QT_LOGGING_TO_CONSOLE", "1")
        .timeout(90)
        .run()?;
    let mut session = read_session(&dir.join("session.json"))?;
    session.environment["peakMemoryMb"] = peak.into();
    Ok(session)
}
