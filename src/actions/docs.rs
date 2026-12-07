use std::io::Write;

use laravel::prelude::*;
use laravel::storage;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::models::{Page, Project};

pub fn markdown(project: &Project, pages: &[Page]) -> String {
    let mut out = format!("# {} documentation\n\n", project.name);

    if let Some(description) = &project.description {
        out.push_str(&format!("{description}\n\n"));
    }

    out.push_str("## Contents\n\n");
    walk(pages, None, 0, &mut |page, depth| {
        out.push_str(&format!("{}- {}\n", "  ".repeat(depth), page.title));
    });

    walk(pages, None, 0, &mut |page, depth| {
        let level = "#".repeat((depth + 2).min(6));
        out.push_str(&format!("\n---\n\n{level} {}\n\n{}\n", page.title, page.body.trim()));
    });

    out
}

pub async fn zip(project: &Project, pages: &[Page]) -> laravel::Result<Vec<u8>> {
    let mut files = vec![("README.md".to_owned(), readme(project, pages).into_bytes())];
    let mut images = Vec::new();

    for (path, page, depth) in paths(pages) {
        let body = relative_images(&page.body, project.id, depth, &mut images);
        files.push((path, format!("# {}\n\n{}\n", page.title, body.trim()).into_bytes()));
    }

    let disk = storage::disk("public")?;
    images.sort();
    images.dedup();

    for name in images {
        if let Ok(bytes) = disk.get(&format!("docs/{}/{name}", project.id)).await {
            files.push((format!("images/{name}"), bytes.to_vec()));
        }
    }

    let mut cursor = std::io::Cursor::new(Vec::new());
    let mut archive = ZipWriter::new(&mut cursor);
    let root = format!("{}-docs", project.key);

    for (path, contents) in files {
        archive.start_file(format!("{root}/{path}"), SimpleFileOptions::default())?;
        archive.write_all(&contents)?;
    }

    archive.finish()?;

    Ok(cursor.into_inner())
}

fn readme(project: &Project, pages: &[Page]) -> String {
    let mut out = format!("# {} documentation\n\n", project.name);

    if let Some(description) = &project.description {
        out.push_str(&format!("{description}\n\n"));
    }

    out.push_str("## Contents\n\n");

    for (path, page, depth) in paths(pages) {
        out.push_str(&format!("{}- [{}]({path})\n", "  ".repeat(depth), page.title));
    }

    out
}

fn paths(pages: &[Page]) -> Vec<(String, &Page, usize)> {
    let mut out = Vec::new();
    collect_paths(pages, None, "", 0, &mut out);
    out
}

fn collect_paths<'a>(
    pages: &'a [Page],
    parent_id: Option<u64>,
    prefix: &str,
    depth: usize,
    out: &mut Vec<(String, &'a Page, usize)>,
) {
    for (index, page) in children(pages, parent_id).into_iter().enumerate() {
        let name = format!("{:02}-{}", index + 1, file_slug(&page.title));
        out.push((format!("{prefix}{name}.md"), page, depth));
        collect_paths(pages, Some(page.id), &format!("{prefix}{name}/"), depth + 1, out);
    }
}

fn walk(pages: &[Page], parent_id: Option<u64>, depth: usize, visit: &mut impl FnMut(&Page, usize)) {
    for page in children(pages, parent_id) {
        visit(page, depth);
        walk(pages, Some(page.id), depth + 1, visit);
    }
}

fn children(pages: &[Page], parent_id: Option<u64>) -> Vec<&Page> {
    pages.iter().filter(|page| page.parent_id == parent_id).collect()
}

fn file_slug(title: &str) -> String {
    let slug = title.ascii().slug();

    if slug.is_empty() { "page".to_owned() } else { slug }
}

fn relative_images(body: &str, project_id: u64, depth: usize, images: &mut Vec<String>) -> String {
    let prefix = format!("/storage/docs/{project_id}/");
    let up = "../".repeat(depth);
    let mut out = String::with_capacity(body.len());
    let mut rest = body;

    while let Some(start) = rest.find(&prefix) {
        out.push_str(&rest[..start]);
        let after = &rest[start + prefix.len()..];
        let end = after
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | '"' | '\''))
            .unwrap_or(after.len());
        let name = &after[..end];

        images.push(name.to_owned());
        out.push_str(&format!("{up}images/{name}"));
        rest = &after[end..];
    }

    out.push_str(rest);
    out
}
