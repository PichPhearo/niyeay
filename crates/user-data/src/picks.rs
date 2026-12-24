use niyeay_dictionary::Pick;
use rusqlite::params;

use crate::{Error, Store};

impl Store {
    /// Remembers the word that the user picked for these letters. Only the last
    /// one is kept, and how often it was picked in a row. Anything besides
    /// letters is not remembered.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn remember_pick(&mut self, typed: &str, text: &str) -> Result<(), Error> {
        if let Some(pick) = Pick::new(typed, text, 1) {
            self.connection.execute(
                "INSERT INTO picks (latin, text, times) VALUES (?1, ?2, 1)
                 ON CONFLICT (latin) DO UPDATE SET
                     times = CASE WHEN text = excluded.text THEN min(times + 1, ?3) ELSE 1 END,
                     text = excluded.text",
                params![pick.latin(), pick.text(), Pick::MAX_TIMES],
            )?;
        }
        Ok(())
    }

    /// # Errors
    ///
    /// Fails when the file cannot be read.
    pub fn picks(&self) -> Result<Vec<Pick>, Error> {
        let mut query = self
            .connection
            .prepare("SELECT latin, text, times FROM picks")?;
        let mut rows = query.query([])?;
        let mut picks = Vec::new();
        while let Some(row) = rows.next()? {
            let (latin, text, times): (String, String, i64) =
                (row.get(0)?, row.get(1)?, row.get(2)?);
            let times = u8::try_from(times).unwrap_or(Pick::MAX_TIMES);
            picks.extend(Pick::new(&latin, &text, times));
        }
        Ok(picks)
    }

    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn forget_picks(&mut self) -> Result<(), Error> {
        self.connection.execute("DELETE FROM picks", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_pick_counts_and_grows() {
        let mut store = Store::in_memory().unwrap();
        let times = |store: &Store| store.picks().unwrap()[0].times();
        for expected in [1, 2, 3, 3] {
            store.remember_pick("Der", "ដើរ").unwrap();
            assert_eq!(times(&store), expected);
        }
        store.remember_pick("der", "ដែរ").unwrap();
        assert_eq!(
            store.picks().unwrap(),
            [Pick::new("der", "ដែរ", 1).unwrap()]
        );

        store.remember_pick("Game", "Game").unwrap();
        store.remember_pick("tv2", "ទៅ").unwrap();
        let picks = store.picks().unwrap();
        assert_eq!(picks.len(), 2);
        assert!(picks[1].keeps_letters());

        store.forget_picks().unwrap();
        assert_eq!(store.picks().unwrap(), []);
    }
}
