use anyhow::Result;

use crate::{
    config::Config,
    db::{Database, models::Bookmark},
};

pub fn run(cfg: &Config, frequent: bool) -> Result<()> {
    let mut db = Database::establish(cfg.db_path())?;

    let bookmarks = if frequent {
        db.list_bookmarks_by_frequency()?
    } else {
        db.list_bookmarks()?
    };

    if bookmarks.is_empty() {
        return Ok(());
    }

    print_bookmarks(&bookmarks, frequent);

    Ok(())
}

fn print_bookmarks(bookmarks: &[Bookmark], frequent: bool) {
    let alias_width = bookmarks
        .iter()
        .map(|bookmark| bookmark.alias.chars().count())
        .max()
        .unwrap_or(0);

    for bookmark in bookmarks {
        if frequent {
            println!(
                "{alias:<width$}  {count:>5}  {path}",
                alias = bookmark.alias,
                width = alias_width,
                count = bookmark.access_count,
                path = bookmark.path
            );
        } else {
            println!(
                "{alias:<width$}  {path}",
                alias = bookmark.alias,
                width = alias_width,
                path = bookmark.path
            );
        }
    }
}
