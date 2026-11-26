use std::time::Duration;

pub fn frame(book: u8, chapter: u8, clock: Duration) -> Vec<String> {
    let tick = (clock.as_millis() / 250) as usize;
    match (book, chapter) {
        (1, 1) | (1, 4) | (6, 8) => shire(tick),
        (1, 2)
        | (1, 5)
        | (1, 7)
        | (1, 9)
        | (1, 10)
        | (3, 9)
        | (4, 4)
        | (5, 7)
        | (5, 8)
        | (6, 7) => interior(tick),
        (1, 3) | (3, 2) | (5, 3) | (5, 5) | (6, 6) => road(tick),
        (1, 6) | (2, 10) | (3, 5) => forest(tick),
        (1, 8) => barrow(tick),
        (1, 11) | (4, 7) => ruins(tick),
        (1, 12) | (2, 8) | (2, 9) | (3, 1) | (4, 5) => river(tick),
        (2, 1) => rivendell(tick),
        (2, 2) | (5, 9) => council(tick),
        (2, 3) | (4, 1) => mountain(tick),
        (2, 4) | (2, 5) => moria(tick),
        (2, 6) | (2, 7) => lorien(tick),
        (3, 3) | (3, 7) | (5, 4) | (5, 6) => battle(tick),
        (3, 4) => ents(tick),
        (3, 6) => hall(tick),
        (3, 8) | (3, 10) => isengard(tick),
        (3, 11) => palantir(tick),
        (4, 2) | (4, 6) => marshes(tick),
        (4, 3) | (5, 10) => gate(tick),
        (4, 8) | (6, 2) => mordor(tick),
        (4, 9) => shelob(tick),
        (4, 10) | (6, 1) => tower(tick),
        (5, 1) | (6, 5) => city(tick),
        (5, 2) => dead(tick),
        (6, 3) => doom(tick),
        (6, 4) => celebration(tick),
        (6, 9) => havens(tick),
        _ => road(tick),
    }
}

fn shire(tick: usize) -> Vec<String> {
    let sparkle = pulse(tick, &["*", "+", ".", "+"]);
    vec![
        format!("       {sparkle}          .              {sparkle}                 ."),
        "                     .-'---'-.                         ".into(),
        "                  .-'  _____  '-.       ___            ".into(),
        "             ___ /   /     \\    \\     /   \\        ".into(),
        "        ___ /   \\  |  ()   |    |___|     |          ".into(),
        "       /   \\    |  |       |    /   \\     |         ".into(),
        "  ____|     |___|__|_______|____|     |_____|________   ".into(),
        " /     \\       o       o        o                     \\  ".into(),
        "/_______\\_____/|\\______/|\\_______/|\\___________________\\ ".into(),
        "   // //       / \\      / \\       / \\       // //       ".into(),
        "  // //       hobbits at Bag End  // //                  ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn interior(tick: usize) -> Vec<String> {
    let flame = pulse(tick, &["^", "&", "^", "%"]);
    vec![
        "  _____________________________________________________  ".into(),
        " |                                                     | ".into(),
        " |    []          []                    _              | ".into(),
        " |    ||          ||                   / \\             | ".into(),
        " |    ||          ||                  /   \\            | ".into(),
        " |  __||__________||__               /_____\\           | ".into(),
        " | |                     |             | |             | ".into(),
        " | |   o           o     |          ___| |___          | ".into(),
        format!(" | |  /|\\         /|\\    |         /   {flame}   \\         | "),
        " | |  / \\         / \\    |        /_______\\        | ".into(),
        " |_|_____________________|       /_________\\       | ".into(),
        " |_____________________ fireplace ____________________| ".into(),
    ]
}

fn road(tick: usize) -> Vec<String> {
    let step = tick % 4;
    let legs = pulse(tick, &["/\\", "//", "/\\", "\\\\"]);
    vec![
        "             .                                      .    ".into(),
        "                         /\\             /\\              ".into(),
        "                /\\      /  \\           /  \\             ".into(),
        "       /\\      /  \\    /    \\         /    \\      /\\    ".into(),
        "      /  \\    /    \\  /      \\   /\\  /      \\    /  \\   ".into(),
        "_____/____\\__/______\\/________\\_/__\\_/________\\__/____\\__".into(),
        "                         o        o                      ".into(),
        format!("                        /|\\      /|\\       {step:>2} km"),
        format!("                        {legs}       {legs}"),
        "      ______________________________________________      ".into(),
        "   __/                                              \\__   ".into(),
        "__/                                                    \\__".into(),
    ]
}

fn forest(tick: usize) -> Vec<String> {
    let eyes = if tick % 4 < 2 { ". ." } else { "- -" };
    vec![
        "      ^^  ^^^       ^^^^         ^^^       ^^^^  ^^      ".into(),
        "     ^^^ ^^^^^     ^^^^^^       ^^^^^     ^^^^^^ ^^^     ".into(),
        "      ||  |||       ||||         |||       ||||  ||      ".into(),
        "      ||  |||       ||||         |||       ||||  ||      ".into(),
        "  ____||__|||_______||||_________|||_______||||__||____   ".into(),
        format!(" /                    {eyes}                              \\ "),
        " |        o                         o                  | ".into(),
        " |       /|\\      ___              /|\\                 | ".into(),
        " |       / \\     /   \\             / \\                 | ".into(),
        " |_______________/_____\\_______________________________| ".into(),
        "      ||    roots below this line are not safe    ||      ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn barrow(tick: usize) -> Vec<String> {
    let fog = " ".repeat(tick % 8);
    vec![
        "               .                 .                      ".into(),
        "          _          _______          _                 ".into(),
        "         | |        /       \\        | |                ".into(),
        "         | |       /  _____  \\       | |                ".into(),
        "    _____| |_____ |  /     \\  | _____| |_____           ".into(),
        "   /               | |     | | |             \\          ".into(),
        "  /                | |     | | |              \\         ".into(),
        " /_________________|_|_____|_|_|_______________\\        ".into(),
        format!("{fog}~~~ ~~~~ ~~~~ ~~~~ ~~~~ ~~~~ ~~~~ ~~~~ ~~~~"),
        "       o                                           o     ".into(),
        "      /|\\        ancient stones, recent fog       /|\\    ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn ruins(tick: usize) -> Vec<String> {
    let bird = pulse(tick, &["v", "-", "v", "^"]);
    vec![
        format!("                        {bird}          {bird}"),
        "              /\\                       /\\                ".into(),
        "       /\\    /  \\       ______        /  \\               ".into(),
        "      /  \\__/    \\     /      \\      /    \\              ".into(),
        "     /            \\   /   __   \\    /      \\             ".into(),
        "    /              | |  |  |  | |  /        \\            ".into(),
        "   /               | |  |  |  | | /          \\           ".into(),
        "  /________________| |__|  |__| |/____________\\          ".into(),
        "                   |__|      |__|                        ".into(),
        "          o                    o                         ".into(),
        "         /|\\                  /|\\                        ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn river(tick: usize) -> Vec<String> {
    let offset = tick % 6;
    let wave = " ".repeat(offset);
    vec![
        "       |       |                           |       |      ".into(),
        "       |       |                           |       |      ".into(),
        "      /|       |\\                         /|       |\\     ".into(),
        "     /_|_______|_\\                       /_|_______|_\\    ".into(),
        "       |  ___  |                           |  ___  |      ".into(),
        "       | |   | |                           | |   | |      ".into(),
        "_______|_|___|_|___________________________|_|___|_|______".into(),
        "             __\\                              __\\         ".into(),
        "        o   /___\\     o                  o   /___\\        ".into(),
        format!("{wave}~~~~~~/~~~~~\\~~~~~~~~~~~~~~~~~~~~~~~~/~~~~~\\~~~~~"),
        format!("{wave}  ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~"),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn rivendell(tick: usize) -> Vec<String> {
    let water = pulse(tick, &["|", "!", "|", ":"]);
    vec![
        "          /\\                                  /\\         ".into(),
        "         /  \\      /\\                /\\      /  \\        ".into(),
        "        /    \\    /  \\      /\\      /  \\    /    \\       ".into(),
        "       /      \\__/    \\    /  \\    /    \\__/      \\      ".into(),
        "      /                \\__/    \\__/              \\     ".into(),
        "                 _..._         _..._                    ".into(),
        "           _____/     \\_______/     \\_____               ".into(),
        "          /      /\\      /\\      /\\       \\              ".into(),
        format!("         /______/  \\____/  \\____/  \\_______\\   {water}    "),
        format!("             |                    |           {water}    "),
        format!("        _____|____________________|_____      {water}    "),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn council(tick: usize) -> Vec<String> {
    let glow = pulse(tick, &["O", "0", "o", "0"]);
    vec![
        "                       o       o                        ".into(),
        "                 o    /|\\     /|\\    o                 ".into(),
        "                /|\\   / \\     / \\   /|\\                ".into(),
        "          o     / \\                       / \\     o     ".into(),
        "         /|\\                                         /|\\ ".into(),
        "   o     / \\            ___________            / \\    o ".into(),
        "  /|\\                  /           \\                 /|\\ ".into(),
        format!("  / \\      ___________/     {glow}     \\___________     / \\ "),
        "            /          |  RING     |          \\         ".into(),
        "           /___________|___________|___________\\        ".into(),
        "                       |___________|                     ".into(),
        "             nine walkers, one dangerous value            ".into(),
    ]
}

fn mountain(tick: usize) -> Vec<String> {
    let snow = pulse(tick, &["*", ".", "+", "."]);
    vec![
        format!("    {snow}       .            {snow}         .          {snow}"),
        "                         /\\                             ".into(),
        "                        /  \\        /\\                  ".into(),
        "               /\\      /    \\      /  \\                 ".into(),
        "              /  \\    / /\\   \\    /    \\                ".into(),
        "             / /\\ \\  / /  \\   \\  / /\\   \\               ".into(),
        "            / /  \\ \\/ /    \\   \\/ /  \\   \\              ".into(),
        "           / /    \\__/      \\___/ /    \\   \\             ".into(),
        "    o     /_/                  \\_/      \\___\\      o    ".into(),
        "   /|\\                                                   /|\\ ".into(),
        "   / \\              the road goes upward               / \\ ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn moria(tick: usize) -> Vec<String> {
    let spark = pulse(tick, &["*", "+", "!", "."]);
    vec![
        "   ___________________________________________________   ".into(),
        "  |        |          |                    |          |  ".into(),
        "  |   _____|_____     |     __________     |_____     |  ".into(),
        "  |  |             |  |    |          |         |     |  ".into(),
        "  |  |             |  |    |   MORIA  |         |     |  ".into(),
        "  |__|_____________|__|____|__________|_________|_____|  ".into(),
        "         |                                   |           ".into(),
        "         |        o                 /\\       |           ".into(),
        format!("         |       /|\\               /{spark}\\      |           "),
        "         |       / \\     _________/  \\      |           ".into(),
        "  _______|______/___\\___/         \\__/\\_____|__________  ".into(),
        "                         \\         /                       ".into(),
        "                          \\_______/    no guard rails       ".into(),
    ]
}

fn lorien(tick: usize) -> Vec<String> {
    let light = pulse(tick, &["*", "+", ".", "+"]);
    vec![
        format!("       {light}      ^^^^             {light}       ^^^^       {light}"),
        "          ^^^^^^^^                  ^^^^^^^^           ".into(),
        "        ^^^^^^^^^^^^              ^^^^^^^^^^^^         ".into(),
        "           ||||||                    ||||||             ".into(),
        "            ||||                      ||||              ".into(),
        "  __________||||______________________||||____________  ".into(),
        " |                         .                          | ".into(),
        " |                       .---.                        | ".into(),
        " |                  o   /     \\   o                   | ".into(),
        " |                 /|\\  \\_____/  /|\\                  | ".into(),
        " |________________/ \\___________/ \\__________________| ".into(),
        "                 the mirror holds possible futures      ".into(),
    ]
}

fn battle(tick: usize) -> Vec<String> {
    let arrow = pulse(tick, &["-->", "--->", "---->", "----->"]);
    vec![
        "  ______________________________________________________  ".into(),
        " |  []  []  []  []  []  []  []  []  []  []  []  []  [] | ".into(),
        " |_____________________________________________________| ".into(),
        "        |                                |               ".into(),
        "   o    |     o                o         |    o          ".into(),
        format!("  /|\\   |    /|\\     {arrow}      /|\\        |   /|\\ "),
        "  / \\   |    / \\               / \\        |   / \\        ".into(),
        "        |                                |               ".into(),
        "  o o o |    o o o o o o o o o o o o o   |   o o o o o   ".into(),
        " /|\\|\\|\\|   /|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\|\\   ".into(),
        " /\\/\\/\\/    \\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/   ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn ents(tick: usize) -> Vec<String> {
    let arm = pulse(tick, &["\\", "|", "/", "|"]);
    vec![
        "          ^^^^^^^               ^^^^^^^                  ".into(),
        "        ^^^^^^^^^^^           ^^^^^^^^^^^                ".into(),
        "          | o o |               | o o |                  ".into(),
        "          |  >  |               |  >  |                  ".into(),
        format!("       ___|_____|___         ___|_____|___       {arm}"),
        "      /   |  |  |   \\       /   |  |  |   \\             ".into(),
        "          |  |  |               |  |  |                   ".into(),
        "         /|  |  |\\             /|  |  |\\                 ".into(),
        "        / |  |  | \\           / |  |  | \\                ".into(),
        "       /  |__|__|  \\         /  |__|__|  \\               ".into(),
        "      /___|     |___\\       /___|     |___\\              ".into(),
        "            Entmoot: please allow several hours             ".into(),
    ]
}

fn hall(tick: usize) -> Vec<String> {
    let light = pulse(tick, &["|", "!", "|", ":"]);
    vec![
        "                      /\\        /\\                       ".into(),
        "               ______/  \\______/  \\______                ".into(),
        "              /      MEDUSELD          \\               ".into(),
        "             /___________________________\\              ".into(),
        "             |  |      |       |      |  |              ".into(),
        "             |  |      |       |      |  |              ".into(),
        format!("             |  |   o  |   {light}   |  o   |  |              "),
        "             |  |  /|\\ |       | /|\\  |  |              ".into(),
        "             |__|__/_\\_|_______|_/_\\__|__|              ".into(),
        "                    |     ___     |                     ".into(),
        "                    |____|___|____|                     ".into(),
        "                 the king is awake again                  ".into(),
    ]
}

fn isengard(tick: usize) -> Vec<String> {
    let water = pulse(tick, &["~", "-", "~", "_"]);
    vec![
        "                          /\\                            ".into(),
        "                         /  \\                           ".into(),
        "                        / /\\ \\                          ".into(),
        "                        | |  | |                          ".into(),
        "                        | |  | |       ORTHANC            ".into(),
        "                        | |  | |                          ".into(),
        "                        |_|__|_|                          ".into(),
        "  ______            ______|  |______             ______   ".into(),
        " /      \\__________/       |  |       \\__________/      \\ ".into(),
        " |                         |  |                          | ".into(),
        format!(
            " |{water}{water}{water}{water}{water}{water}{water}{water}{water}{water}____|__|____{water}{water}{water}{water}{water}{water}{water}{water}{water}{water}| "
        ),
        " ~~~~~~~~~~~~~~~~~~ the river has root access ~~~~~~~~~~~ ".into(),
    ]
}

fn palantir(tick: usize) -> Vec<String> {
    let eye = pulse(tick, &["O", "0", "@", "0"]);
    vec![
        "                                                        ".into(),
        "                         .-----.                        ".into(),
        "                      .-'       '-.                     ".into(),
        "                     /             \\                    ".into(),
        format!("                    |       {eye}       |                   "),
        "                    |      /|\\      |                   ".into(),
        "                     \\     / | \\     /                    ".into(),
        "                      '-.  \\ | /  .-'                     ".into(),
        "                         '--\\|/--'                        ".into(),
        "                         ___|___                          ".into(),
        "                        /_______\\                         ".into(),
        "                  unauthorized connection active          ".into(),
    ]
}

fn marshes(tick: usize) -> Vec<String> {
    let light = pulse(tick, &["*", "+", ".", "+"]);
    vec![
        "              .                         .                ".into(),
        "     ~   ~          ~      ~       ~         ~    ~      ".into(),
        format!("  ~      {light}    ~        ~      {light}         ~       ~"),
        "       _____                              _____          ".into(),
        "      /     \\          ~       ~         /     \\         ".into(),
        "     /       \\      ~       ~           /       \\        ".into(),
        "~~~~/_________\\~~~~~~~~~~~~~~~~~~~~~~~/_________\\~~~~~~~".into(),
        "       o          ~       ~        o                     ".into(),
        "      /|\\    ~         ~          /|\\                    ".into(),
        "      / \\   ~      dead lights    / \\   ~                 ".into(),
        " ~         ~       ~         ~         ~       ~          ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn gate(tick: usize) -> Vec<String> {
    let watch = pulse(tick, &["<", "-", ">", "-"]);
    vec![
        "       _________                             _________    ".into(),
        "      |         |                           |         |   ".into(),
        format!("      |    {watch}    |                           |    {watch}    |   "),
        "      |    /|\\   |                           |   /|\\    |   ".into(),
        "  ____|____|_____|___________________________|___|____|___".into(),
        " |    |         |                           |         |  | ".into(),
        " |    |         |      MORANNON             |         |  | ".into(),
        " |    |         |    _______________        |         |  | ".into(),
        " |    |         |   /               \\       |         |  | ".into(),
        " |____|_________|__|    CLOSED      |_______|_________|__| ".into(),
        "                  |   /         \\   |                     ".into(),
        "      o    o      |__/           \\__|       o    o        ".into(),
    ]
}

fn mordor(tick: usize) -> Vec<String> {
    let eye = pulse(tick, &["O", "0", "@", "0"]);
    vec![
        "                         /^^^^^\\                        ".into(),
        format!("                        /  {eye}   \\                       "),
        "                       /  /|\\   \\                       ".into(),
        "                      /__/ | \\___\\                      ".into(),
        "                     /     |      \\                     ".into(),
        "              /\\    /      |       \\    /\\              ".into(),
        "             /  \\  /       |        \\  /  \\             ".into(),
        "       o    /    \\/        |         \\/    \\      o     ".into(),
        "      /|\\  /               |               \\    /|\\    ".into(),
        "      / \\ /________________________________|____________\\ ".into(),
        "       /|\\                                               ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn shelob(tick: usize) -> Vec<String> {
    let leg = pulse(tick, &["/", "|", "\\", "|"]);
    vec![
        " \\       /       \\       /       \\       /       \\       /  ".into(),
        "  \\     /         \\     /         \\     /         \\     /   ".into(),
        "   \\   /           \\   /           \\   /           \\   /    ".into(),
        "    \\ /             \\ /             \\ /             \\ /     ".into(),
        "-----X---------------X---------------X---------------X----- ".into(),
        "    / \\             / \\             / \\             / \\     ".into(),
        format!("   /   \\       {leg}  .-----.  {leg}     /   \\                  "),
        "              --- /  o o  \\ ---                            ".into(),
        "              --- \\  __   / ---                            ".into(),
        "                  \\______/                               ".into(),
        "        o                              SHELOB              ".into(),
        "       /|\\              one hobbit, too many legs           ".into(),
    ]
}

fn tower(tick: usize) -> Vec<String> {
    let light = pulse(tick, &["*", "+", ".", "+"]);
    vec![
        "                         _______                        ".into(),
        "                        |       |                       ".into(),
        format!("                        |   {light}   |                       "),
        "                        |_______|                       ".into(),
        "                        |       |                       ".into(),
        "                    ____|       |____                   ".into(),
        "                   |    |       |    |                  ".into(),
        "                   |    |       |    |                  ".into(),
        "                   |____|       |____|                  ".into(),
        "                        |       |                       ".into(),
        "        o               |       |                       ".into(),
        "       /|\\        CIRITH UNGOL                          ".into(),
    ]
}

fn city(tick: usize) -> Vec<String> {
    let flag = pulse(tick, &["~", "-", "~", "_"]);
    vec![
        format!("                           |{flag}"),
        "                           |                             ".into(),
        "                       ____|____                         ".into(),
        "                      /         \\                        ".into(),
        "                  ___/___________\\___                    ".into(),
        "                 /                   \\                   ".into(),
        "             ___/_____________________\\___               ".into(),
        "            /                           \\              ".into(),
        "        ___/_____________________________\\___          ".into(),
        "       /          MINAS TIRITH               \\         ".into(),
        "   ___/_______________________________________\\___      ".into(),
        "  /_______________________________________________\\     ".into(),
    ]
}

fn dead(tick: usize) -> Vec<String> {
    let ghost = pulse(tick, &["o", "O", "o", "0"]);
    vec![
        "   ___________________________________________________   ".into(),
        "  /                                                   \\  ".into(),
        " /     .-.        .-.        .-.        .-.            \\ ".into(),
        format!("|     ( {ghost} )      ( {ghost} )      ( {ghost} )      ( {ghost} )           |"),
        " |      | |        | |        | |        | |             | ".into(),
        " |     /   \\      /   \\      /   \\      /   \\            | ".into(),
        " |    /     \\    /     \\    /     \\    /     \\           | ".into(),
        " |    |     |    |     |    |     |    |     |           | ".into(),
        " |____|_____|____|_____|____|_____|____|_____|___________| ".into(),
        "                         o                               ".into(),
        "                        /|\\       the oath is due        ".into(),
        "                        / \\                              ".into(),
    ]
}

fn doom(tick: usize) -> Vec<String> {
    let lava = pulse(tick, &["!", "^", "%", "&"]);
    vec![
        "                         /\\                             ".into(),
        "                        /  \\                            ".into(),
        "                       / /\\ \\                           ".into(),
        "                      / /  \\ \\                          ".into(),
        "                     / /    \\ \\                         ".into(),
        "              o     / /      \\ \\                        ".into(),
        "             /|\\   / /   O    \\ \\                       ".into(),
        "             / \\  /_/__________\\_\\                      ".into(),
        "                /   |        |   \\                      ".into(),
        format!("               /____|  {lava}{lava}{lava}{lava}  |____\\                     "),
        "              /     |________|     \\                    ".into(),
        "~~~~~~~~~~~~~/_______ DROP RING ___\\~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn celebration(tick: usize) -> Vec<String> {
    let firework = pulse(tick, &["*", "+", "x", "+"]);
    vec![
        format!("            \\ | /           {firework}           \\ | /"),
        "             \\|/         -- + --           \\|/          ".into(),
        format!("          --- {firework} ---                       --- {firework} ---"),
        "             /|\\                           /|\\          ".into(),
        "            / | \\                         / | \\         ".into(),
        "                                                        ".into(),
        "         \\o/     \\o/     \\o/     \\o/     \\o/     \\o/    ".into(),
        "          |       |       |       |       |       |      ".into(),
        "         / \\     / \\     / \\     / \\     / \\     / \\    ".into(),
        "  _____________________________________________________  ".into(),
        "                FIELD OF CORMALLEN: HOORAY                ".into(),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn havens(tick: usize) -> Vec<String> {
    let sail = if tick % 4 < 2 { "/" } else { "|" };
    let wave = " ".repeat(tick % 5);
    vec![
        "                    .                       .            ".into(),
        "          .                       .                      ".into(),
        "                                    |\\                   ".into(),
        format!("                                    |{sail}~                "),
        "                                    | \\                  ".into(),
        "                                    |  \\                 ".into(),
        "                             _______|___\\____            ".into(),
        "                             \\               /           ".into(),
        "                              \\_____________/            ".into(),
        format!("{wave}~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ GREY HAVENS ~~~~~~~~"),
        format!("{wave}  ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~"),
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~".into(),
    ]
}

fn pulse<'a>(tick: usize, values: &'a [&str]) -> &'a str {
    values[tick % values.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::script;

    #[test]
    fn every_chapter_has_nonempty_art() {
        let mut chapters = [0_u8; 6];

        for scene in script() {
            let book = (scene.book - 1) as usize;
            chapters[book] += 1;
            let lines = frame(
                scene.book,
                chapters[book],
                Duration::from_millis(chapters[book] as u64 * 250),
            );

            assert!(!lines.is_empty(), "{}", scene.title);
            assert!(lines.iter().all(|line| !line.is_empty()), "{}", scene.title);
        }
    }
}
