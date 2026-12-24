//! React adapter: Vite build, then Playwright through `adapters/react`.

use super::process::Job;
use super::*;
use crate::project::anui_home;

pub fn commands() -> Vec<String> {
    vec!["node_modules/.bin/vite build".into(), "bun adapters/react/driver.ts <request>".into()]
}

pub fn build(project: &Project, dir: &Path) -> Result<PathBuf> {
    let vite = project.root.join("node_modules/.bin/vite");
    if !vite.is_file() {
        return Err(Diagnostic::new("project.dependencies", "node_modules is missing or has no Vite")
            .subject("package.json")
            .fix("run `bun install --ignore-scripts` in the project")
            .into());
    }
    Job::new(vite, &project.root, dir.join("build.log")).args(["build"]).timeout(120).run()?;
    Ok(project.root.join("dist"))
}

pub fn drive(dist: &Path, scenario: &Scenario, dir: &Path, rules: bool) -> Result<Session> {
    let adapter = anui_home()?.join("adapters/react");
    let request = write_request(dir, dist, scenario, rules)?;
    Job::new("bun", &adapter, dir.join("driver.log"))
        .args(["driver.ts".as_ref(), request.as_os_str()])
        .timeout(90)
        .run()?;
    read_session(&dir.join("session.json"))
}
