-- This file should undo anything in `up.sql`
DROP INDEX IF EXISTS idx_bookmarks_access_count;
DROP TABLE IF EXISTS bookmarks;
