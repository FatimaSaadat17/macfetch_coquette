pub mod constants;

use super::theme::{Pink, BLUSH, PINK, ROSE};

pub fn generate_logo(name: &str) -> Vec<(&'static str, Option<Pink>)> {
    match name {
        constants::GABRIEL => [
            "            .xWXc ",
            "            :XMMx.",
            "    .;lodddkXMMX: ",
            "  'dKWMMMMMMMMXc  ",
            " :KMMNkWMMWXWMWx. ",
            "'0MMKK'    'KWMWo ",
            ":XMMx:      :XMMx.",
            "'0MMXc.    .xWMNl ",
            " ;KMMNOollxKWMNd. ",
            "  .o0NMMMMMMMWx.  ",
            "    .,clodkXMMNo. ",
            " .';.      'kWMNl ",
            ",KMNl       :XMMx.",
            ",KMM0;     .dWMWo ",
            " cXMMXxcmxoOWMWk. ",
            "  ,xXWMMMMMMW0l.  ",
            "   .;xXWMWN0l.    ",
        ]
        .into_iter()
        .map(|line| (line, None))
        .collect(),
        _ => [
            (r"    .----.           .----.", BLUSH),
            (r"  .'MMMMMM`-.     .-'MMMMMM`.", BLUSH),
            (r" /MMM'   `MMMb. .dMMM'   `MMM\", BLUSH),
            (r"|MMM       `MMM MMM'       MMM|", PINK),
            (r"|MM    `-.   .---.   .-'    MM|", PINK),
            (r"|MMm      `./MMMMM\.'      mMM|", PINK),
            (r"|MMMmm...--|MMMMMMM|--...mmMMM|", ROSE),
            (r" \MMMMM_.-' \MMMMM/ `-._MMMMM/", ROSE),
            (r"  `---'  .MM/`---'\MM.  `---'", ROSE),
            (r"        /MM/       \MM\", BLUSH),
            (r"   *   /MM/         \MM\   *", BLUSH),
            (r"      /MMM|         |MMM\", BLUSH),
            (r"    .dMMMM|         |MMMMb.", PINK),
            (r"  .dMMMMMM|         |MMMMMMb.", PINK),
            (r"  `---.MMM|         |MMM.---'", PINK),
            (r"       `MM|         |MM'", ROSE),
            (r"         `|         |'", ROSE),
        ]
        .into_iter()
        .map(|(line, color)| (line, Some(color)))
        .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_logo_darwin_returns_correct_lines() {
        let logo = generate_logo(constants::DARWIN);
        assert_eq!(logo.len(), 17);
    }

    #[test]
    fn test_generate_logo_gabriel_returns_correct_lines() {
        let logo = generate_logo(constants::GABRIEL);
        assert_eq!(logo.len(), 17);
    }

    #[test]
    fn test_generate_logo_unknown_defaults_to_darwin() {
        let logo = generate_logo("unknown");
        assert_eq!(logo.len(), 17);
    }
}
