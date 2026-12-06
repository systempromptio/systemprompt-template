use std::fs;
use std::path::Path;

use systemprompt_plans_runner::skills::{Roots, brief, list};

fn skill(root: &Path, place: &str, id: &str, name: Option<&str>) {
    let folder = root.join(place).join("skills").join(id);
    fs::create_dir_all(&folder).unwrap();
    let front = name.map_or_else(String::new, |name| format!("name: {name}\n"));
    fs::write(
        folder.join("SKILL.md"),
        format!("---\n{front}description: d\n---\nbody"),
    )
    .unwrap();
}

#[test]
fn the_skill_nearest_the_project_wins_and_home_skills_are_offered() {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let project = work.path().join("app");
    fs::create_dir_all(&project).unwrap();
    skill(home.path(), ".claude", "review", None);
    skill(home.path(), ".agents", "shared", Some("deploy"));
    skill(&project, ".agents", "deploy", None);
    let roots = Roots {
        home: Some(home.path().to_path_buf()),
        claude: true,
        project: true,
    };
    let found = list(&project, &roots);
    let ids: Vec<&str> = found.iter().map(|skill| skill.id.as_str()).collect();
    assert_eq!(ids, ["deploy", "review"]);
    let deploy = &found[0];
    assert!(deploy.path.starts_with(fs::canonicalize(&project).unwrap()));
    assert!(brief(&found).contains("- review:"));
}

#[test]
fn claude_skills_can_be_turned_off_and_a_file_without_front_is_not_a_skill() {
    let home = tempfile::tempdir().unwrap();
    skill(home.path(), ".claude", "review", None);
    let broken = home.path().join(".agents/skills/broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("SKILL.md"), "no front").unwrap();
    let roots = Roots {
        home: Some(home.path().to_path_buf()),
        claude: false,
        project: false,
    };
    assert_eq!(list(home.path(), &roots).len(), 0);
}
