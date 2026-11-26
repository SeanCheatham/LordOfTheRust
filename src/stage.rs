pub const BOOK_TITLES: [&str; 6] = [
    "THE DEPARTURE FROM THE SHIRE",
    "THE FELLOWSHIP OF THE CRATE",
    "THE TWO TOWERS AND THREE HUNTERS",
    "THE ROAD INTO MORDOR",
    "THE WAR OF THE RING",
    "THE RETURN AND THE LAST SHIP",
];

pub enum Event {
    Action(&'static str),
    Dialogue {
        speaker: &'static str,
        text: &'static str,
    },
    Code(&'static str),
}

pub struct Scene {
    pub book: u8,
    pub title: &'static str,
    pub events: Vec<Event>,
}

pub fn act(text: &'static str) -> Event {
    Event::Action(text)
}

pub fn say(speaker: &'static str, text: &'static str) -> Event {
    Event::Dialogue { speaker, text }
}

pub fn code(source: &'static str) -> Event {
    Event::Code(source)
}

pub struct Production {
    book: u8,
    chapter: u8,
}

impl Production {
    pub fn new() -> Self {
        println!("THE LORD OF THE RUST");
        println!("A complete 62-chapter stage parody in six books.");
        println!("All narration and dialogue are original.");
        Self {
            book: 0,
            chapter: 0,
        }
    }

    pub fn perform(mut self, scenes: &[Scene]) {
        for scene in scenes {
            if scene.book != self.book {
                self.book = scene.book;
                self.chapter = 0;
                self.print_book_header();
            }

            self.chapter += 1;
            println!("\nCHAPTER {}: {}", self.chapter, scene.title.to_uppercase());

            for event in &scene.events {
                match event {
                    Event::Action(text) => println!("  {text}"),
                    Event::Dialogue { speaker, text } => println!("  {speaker}: {text}"),
                    Event::Code(source) => println!("      > {source}"),
                }
            }
        }

        println!("\n================ CURTAIN ================");
        println!("All 62 chapters have been performed.");
        println!("The Ring was dropped. The actors were not.");
    }

    fn print_book_header(&self) {
        println!("\n============================================================");
        println!(
            "BOOK {} OF VI: {}",
            self.book,
            BOOK_TITLES[(self.book - 1) as usize]
        );
        println!("============================================================");
    }
}
