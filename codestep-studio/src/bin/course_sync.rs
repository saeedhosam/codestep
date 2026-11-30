#![allow(dead_code)]

#[path = "../local_store.rs"]
mod local_store;
#[path = "../supabase_admin.rs"]
mod supabase_admin;

use local_store::{save_local_course, validate_course};
use std::collections::HashSet;
use std::path::Path;
use supabase_admin::{AdminCourse, fetch_all_courses, save_course};

fn load_course_file(path: &Path) -> Result<AdminCourse, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON in {}: {e}", path.display()))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        eprintln!(
            "Usage:\n  course-sync validate <file.json>...\n  course-sync push <file.json>...\n  course-sync dump"
        );
        std::process::exit(2);
    };

    match cmd.as_str() {
        "validate" => {
            let files: Vec<String> = args.collect();
            if files.is_empty() {
                eprintln!("error: specify at least one course JSON file to validate");
                std::process::exit(2);
            }
            let mut seen_slugs: HashSet<String> = HashSet::new();
            let mut failed = false;
            for file in &files {
                let path = Path::new(file);
                match load_course_file(path).and_then(|c| validate_course(&c).map(|()| c)) {
                    Ok(course) => {
                        if !seen_slugs.insert(course.bundle.slug.clone()) {
                            eprintln!(
                                "ERR {}: duplicate course slug '{}' across course files",
                                file, course.bundle.slug
                            );
                            failed = true;
                        } else {
                            println!(
                                "OK  {}  ({}: {} seasons, {} episodes)",
                                file,
                                course.bundle.slug,
                                course.bundle.seasons.len(),
                                course.bundle.total_episodes()
                            );
                        }
                    }
                    Err(err) => {
                        eprintln!("ERR {}: {err}", file);
                        failed = true;
                    }
                }
            }
            if failed {
                std::process::exit(1);
            }
        }
        "push" => {
            let files: Vec<String> = args.collect();
            if files.is_empty() {
                eprintln!("error: specify at least one course JSON file to push");
                std::process::exit(2);
            }
            let existing = match fetch_all_courses() {
                Ok(list) => list,
                Err(err) => {
                    eprintln!("ERR: failed to fetch existing courses from Supabase: {err}");
                    std::process::exit(1);
                }
            };
            let mut seen_slugs: HashSet<String> = HashSet::new();
            let mut failed = false;
            for file in &files {
                let path = Path::new(file);
                match load_course_file(path) {
                    Ok(mut course) => {
                        if let Err(err) = validate_course(&course) {
                            eprintln!("ERR {file}: {err}");
                            failed = true;
                            continue;
                        }
                        if !seen_slugs.insert(course.bundle.slug.clone()) {
                            eprintln!(
                                "ERR {file}: duplicate course slug '{}' across course files",
                                course.bundle.slug
                            );
                            failed = true;
                            continue;
                        }
                        if course.remote_id.is_none()
                            && let Some(found) =
                                existing.iter().find(|c| c.bundle.slug == course.bundle.slug)
                        {
                            course.remote_id = found.remote_id.clone();
                        }
                        match save_course(&course) {
                            Ok(id) => {
                                println!("SYNCED {} -> Supabase course id {id}", course.bundle.slug);
                            }
                            Err(err) => {
                                eprintln!("ERR {file}: {err}");
                                failed = true;
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("ERR {file}: {err}");
                        failed = true;
                    }
                }
            }
            if failed {
                std::process::exit(1);
            }
        }
        "dump" => match fetch_all_courses() {
            Ok(courses) => {
                for course in &courses {
                    match save_local_course(course) {
                        Ok(path) => println!("WROTE {}", path.display()),
                        Err(err) => {
                            eprintln!("ERR {}: {err}", course.bundle.slug);
                            std::process::exit(1);
                        }
                    }
                }
                println!("Dumped {} courses to courses/.", courses.len());
            }
            Err(err) => {
                eprintln!("ERR: {err}");
                std::process::exit(1);
            }
        },
        other => {
            eprintln!("Unknown command '{other}'. Expected: validate | push | dump");
            std::process::exit(2);
        }
    }
}
