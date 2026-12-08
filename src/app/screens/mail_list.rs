use color_eyre::{eyre::bail, Result};

use crate::lore::{
    application::{cache::CacheMode, handle::LoreApiHandle},
    domain::mailing_list::MailingList,
};

#[derive(Clone)]
pub struct MailingListSelectionState {
    pub mailing_lists: Vec<MailingList>,
    pub target_list: String,
    pub possible_mailing_lists: Vec<MailingList>,
    pub highlighted_list_index: usize,
}

impl MailingListSelectionState {
    pub async fn refresh_available_mailing_lists(
        &mut self,
        lore_api: &LoreApiHandle,
        mode: CacheMode,
    ) -> Result<()> {
        match lore_api.fetch_available_lists(mode).await {
            Ok(available_mailing_lists) => {
                self.mailing_lists = available_mailing_lists;
            }
            Err(e) => {
                bail!(format!("{e:#?}"));
            }
        };

        self.clear_target_list();

        Ok(())
    }

    pub fn remove_last_target_list_char(&mut self) {
        if !self.target_list.is_empty() {
            self.target_list.pop();
            self.process_possible_mailing_lists();
        }
    }

    pub fn push_char_to_target_list(&mut self, ch: char) {
        self.target_list.push(ch);
        self.process_possible_mailing_lists();
    }

    pub fn clear_target_list(&mut self) {
        self.target_list.clear();
        self.process_possible_mailing_lists();
    }

    /// The list name part of the input; anything after a space is a lore search query.
    pub fn typed_list_name(&self) -> &str {
        self.target_list.split(' ').next().unwrap_or_default()
    }

    fn process_possible_mailing_lists(&mut self) {
        // lore's `all` archive is skipped when fetching lists; offer it here
        let all = (!self.mailing_lists.is_empty())
            .then(|| MailingList::new("all", "All lists archived on lore.kernel.org"));
        let possible_mailing_lists = all
            .iter()
            .chain(&self.mailing_lists)
            .filter(|mailing_list| mailing_list.name().starts_with(self.typed_list_name()))
            .cloned()
            .collect::<Vec<_>>();

        self.possible_mailing_lists = possible_mailing_lists;
        self.highlighted_list_index = 0;
    }

    pub fn highlight_below_list(&mut self) {
        if self.highlighted_list_index + 1 < self.possible_mailing_lists.len() {
            self.highlighted_list_index += 1;
        }
    }

    pub fn highlight_above_list(&mut self) {
        self.highlighted_list_index = self.highlighted_list_index.saturating_sub(1);
    }

    pub fn has_valid_target_list(&self) -> bool {
        let list_length = self.possible_mailing_lists.len(); // Possible mailing list length
        let list_index = self.highlighted_list_index; // Index of the selected mailing list

        if list_index < list_length {
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_last_target_list_char_empty_target_list() {
        let possible_mailing_lists = vec![MailingList::new("mailing list", "")];
        let highlighted_list_index = 9;
        let mut selection = MailingListSelectionState {
            mailing_lists: vec![],
            target_list: "".to_string(),
            possible_mailing_lists: possible_mailing_lists.clone(),
            highlighted_list_index,
        };

        selection.remove_last_target_list_char();

        // nothing changes
        assert!(selection.target_list.is_empty());
        assert_eq!(selection.possible_mailing_lists, possible_mailing_lists);
        assert_eq!(selection.highlighted_list_index, highlighted_list_index);
    }

    #[test]
    fn test_remove_last_target_list_char_non_empty_target_list() {
        let mailing_lists = vec![
            MailingList::new("target", ""),
            MailingList::new("non target", ""),
        ];
        let highlighted_list_index = 9;
        let mut selection = MailingListSelectionState {
            mailing_lists: mailing_lists.clone(),
            target_list: "target".to_string(),
            possible_mailing_lists: vec![],
            highlighted_list_index,
        };

        selection.remove_last_target_list_char();

        // nothing changes
        assert_eq!(selection.target_list, "targe".to_string());
        assert_eq!(
            selection.possible_mailing_lists,
            vec![mailing_lists[0].clone()]
        );
        assert_eq!(selection.highlighted_list_index, 0);
    }

    #[test]
    fn test_push_char_to_target_list() {
        let mailing_lists = vec![
            MailingList::new("target", ""),
            MailingList::new("non target", ""),
        ];
        let mut selection = MailingListSelectionState {
            mailing_lists: mailing_lists.clone(),
            target_list: "targe".to_string(),
            possible_mailing_lists: vec![],
            highlighted_list_index: 2,
        };

        selection.push_char_to_target_list('t');
        assert_eq!(selection.target_list, "target".to_string());
        assert_eq!(
            selection.possible_mailing_lists,
            vec![mailing_lists[0].clone()]
        );
        assert_eq!(selection.highlighted_list_index, 0);
    }

    #[test]
    fn test_clear_target_list() {
        let mut selection = MailingListSelectionState {
            mailing_lists: vec![],
            target_list: "some value".to_string(),
            possible_mailing_lists: vec![MailingList::new("match", "")],
            highlighted_list_index: 3,
        };

        selection.clear_target_list();
        assert_eq!(selection.target_list, "");
        assert_eq!(selection.highlighted_list_index, 0);
        assert!(selection.possible_mailing_lists.is_empty());
    }

    #[test]
    fn test_all_archive_is_offered() {
        let mut selection = MailingListSelectionState {
            mailing_lists: vec![MailingList::new("amd-gfx", "")],
            target_list: "".to_string(),
            possible_mailing_lists: vec![],
            highlighted_list_index: 0,
        };

        selection.push_char_to_target_list('a');
        selection.push_char_to_target_list('l');
        assert_eq!(selection.possible_mailing_lists.len(), 1);
        assert_eq!(selection.possible_mailing_lists[0].name(), "all");
    }

    #[test]
    fn test_process_possible_mailing_lists() {
        struct TestCase {
            mailing_lists: Vec<MailingList>,
            target_list: &'static str,
            highlighted_list_index: usize,
            expected_possible_mailing_lists: Vec<MailingList>,
            test_name: &'static str,
        }

        let test_cases = vec![
            TestCase {
                mailing_lists: vec![],
                target_list: "",
                highlighted_list_index: 0,
                expected_possible_mailing_lists: vec![],
                test_name: "everything empty",
            },
            TestCase {
                mailing_lists: vec![],
                target_list: "",
                highlighted_list_index: 9,
                expected_possible_mailing_lists: vec![],
                test_name: "empty mailing and target list and custom list index",
            },
            TestCase {
                mailing_lists: vec![],
                target_list: "target",
                highlighted_list_index: 0,
                expected_possible_mailing_lists: vec![],
                test_name: "not empty target list, but empty mailing list",
            },
            {
                let mailing_list = MailingList::new("target", "");
                TestCase {
                    mailing_lists: vec![mailing_list.clone()],
                    target_list: "target",
                    highlighted_list_index: 0,
                    expected_possible_mailing_lists: vec![mailing_list],
                    test_name: "mailing list with name = target_list",
                }
            },
            {
                let mailing_list = MailingList::new("Target", "");
                TestCase {
                    mailing_lists: vec![mailing_list.clone()],
                    target_list: "target",
                    highlighted_list_index: 0,
                    expected_possible_mailing_lists: vec![],
                    test_name: "match should be case sensitive",
                }
            },
            {
                let mailing_list_1 = MailingList::new("targetSUFIX", "");
                let mailing_list_2 = MailingList::new("target suffix", "");
                TestCase {
                    mailing_lists: vec![mailing_list_1.clone(), mailing_list_2.clone()],
                    target_list: "target",
                    highlighted_list_index: 2, // this will be changed to 0
                    expected_possible_mailing_lists: vec![mailing_list_1, mailing_list_2],
                    test_name: "two valid mailing lists",
                }
            },
            {
                let invalid_mailing_list_1 = MailingList::new("PREFIXtarget", "");
                let invalid_mailing_list_2 = MailingList::new("PREFIX target", "");
                let invalid_mailing_list_3 = MailingList::new("Target", "");
                TestCase {
                    mailing_lists: vec![
                        invalid_mailing_list_1,
                        invalid_mailing_list_2,
                        invalid_mailing_list_3,
                    ],
                    target_list: "target",
                    highlighted_list_index: 0,
                    expected_possible_mailing_lists: vec![],
                    test_name: "invalida mailing lists",
                }
            },
        ];

        for test_case in test_cases {
            let mut mailing_list_selection = MailingListSelectionState {
                mailing_lists: test_case.mailing_lists,
                target_list: test_case.target_list.to_string(),
                possible_mailing_lists: vec![],
                highlighted_list_index: test_case.highlighted_list_index,
            };

            mailing_list_selection.process_possible_mailing_lists();
            let possible_mailing_lists = mailing_list_selection.possible_mailing_lists;
            assert_eq!(
                possible_mailing_lists, test_case.expected_possible_mailing_lists,
                "Failed possible_mailing_lists assert for test: {}",
                test_case.test_name
            );

            let highlighted_list_index = mailing_list_selection.highlighted_list_index;
            let expected_highlighted_list_index = 0;
            assert_eq!(highlighted_list_index, expected_highlighted_list_index);
        }
    }

    #[test]
    fn test_highlight_below_list() {
        let possible_mailing_lists = vec![
            MailingList::new("some-list", ""),
            MailingList::new("some-list-2", ""),
        ];
        let mut selection = MailingListSelectionState {
            mailing_lists: vec![],
            target_list: "".to_string(),
            possible_mailing_lists,
            highlighted_list_index: 0,
        };

        selection.highlight_below_list();
        assert_eq!(selection.highlighted_list_index, 1);

        // should not increment beyond the end
        selection.highlight_below_list();
        assert_eq!(selection.highlighted_list_index, 1);
    }

    #[test]
    fn test_highlight_above_list() {
        let mailing_list = MailingList::new("some-list", "");
        let mut selection = MailingListSelectionState {
            mailing_lists: vec![],
            target_list: "".to_string(),
            possible_mailing_lists: vec![mailing_list.clone(), mailing_list.clone()],
            highlighted_list_index: 2,
        };

        selection.highlight_above_list();
        assert_eq!(selection.highlighted_list_index, 1);

        selection.highlight_above_list();
        assert_eq!(selection.highlighted_list_index, 0);

        // Should not go negative (saturating_sub)
        selection.highlight_above_list();
        assert_eq!(selection.highlighted_list_index, 0);
    }

    #[test]
    fn test_has_valid_target_list() {
        let mailing_list = MailingList::new("some-list", "");
        let selection_valid = MailingListSelectionState {
            mailing_lists: vec![],
            target_list: "".to_string(),
            possible_mailing_lists: vec![mailing_list.clone()],
            highlighted_list_index: 0,
        };
        assert!(selection_valid.has_valid_target_list());

        let selection_invalid = MailingListSelectionState {
            mailing_lists: vec![],
            target_list: "".to_string(),
            possible_mailing_lists: vec![mailing_list.clone()],
            highlighted_list_index: 5, // Out of bounds
        };
        assert!(!selection_invalid.has_valid_target_list());
    }
}
