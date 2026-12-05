use laravel::db::seeder;
use laravel::model::create;
use laravel::str::Str as _;

use crate::features::authors::author::Author;
use crate::features::books::book::Book;
use crate::features::reviews::review::Review;
use crate::features::users::role::Role;
use crate::features::users::user::User;

struct SeedAuthor {
    name: &'static str,
    bio: &'static str,
    books: &'static [SeedBook],
}

struct SeedBook {
    title: &'static str,
    year: i32,
    summary: &'static str,
}

struct SeedReview {
    title: &'static str,
    rating: i16,
    body: &'static str,
}

/// The D12 example's 8 books (Tolkien, Asimov, Le Guin), plus a few modern sagas so the catalog
/// spans several pages.
const CATALOG: &[SeedAuthor] = &[
    SeedAuthor {
        name: "J.R.R. Tolkien",
        bio: "Oxford philologist who built Middle-earth from the languages up.",
        books: &[
            SeedBook {
                title: "The Hobbit",
                year: 1937,
                summary: "Bilbo Baggins is hired as a burglar by thirteen dwarves and comes home with a ring.",
            },
            SeedBook {
                title: "The Fellowship of the Ring",
                year: 1954,
                summary: "Frodo inherits a ring that must never be used, and leaves the Shire to destroy it.",
            },
            SeedBook {
                title: "The Two Towers",
                year: 1954,
                summary: "The fellowship is broken. Rohan rides to war while Frodo and Sam head for Mordor.",
            },
            SeedBook {
                title: "The Return of the King",
                year: 1955,
                summary: "Gondor is besieged, and two hobbits climb Mount Doom.",
            },
        ],
    },
    SeedAuthor {
        name: "Isaac Asimov",
        bio: "Biochemist and prolific writer of science fiction and popular science.",
        books: &[
            SeedBook {
                title: "Foundation",
                year: 1951,
                summary: "Hari Seldon predicts the fall of the Galactic Empire and plans to shorten the dark age.",
            },
            SeedBook {
                title: "Foundation and Empire",
                year: 1952,
                summary: "The Foundation faces a dying Empire, then the Mule, whom no equation foresaw.",
            },
            SeedBook {
                title: "I, Robot",
                year: 1950,
                summary: "Nine stories about robots bound by the Three Laws, and the loopholes in them.",
            },
        ],
    },
    SeedAuthor {
        name: "Ursula K. Le Guin",
        bio: "Novelist of Earthsea and the Hainish cycle, essayist and translator.",
        books: &[
            SeedBook {
                title: "A Wizard of Earthsea",
                year: 1968,
                summary: "Young Ged unleashes a shadow through pride and must hunt it across the archipelago.",
            },
            SeedBook {
                title: "The Left Hand of Darkness",
                year: 1969,
                summary: "An envoy on the winter planet Gethen learns to trust a people without fixed gender.",
            },
        ],
    },
    SeedAuthor {
        name: "J.K. Rowling",
        bio: "British author of the seven-book Harry Potter series.",
        books: &[
            SeedBook {
                title: "Harry Potter and the Philosopher's Stone",
                year: 1997,
                summary: "An orphan learns on his eleventh birthday that he is a wizard, and boards a train to Hogwarts.",
            },
            SeedBook {
                title: "Harry Potter and the Chamber of Secrets",
                year: 1998,
                summary: "Students are found petrified, and a voice in the walls only Harry can hear.",
            },
            SeedBook {
                title: "Harry Potter and the Prisoner of Azkaban",
                year: 1999,
                summary: "A murderer escapes the wizard prison, and everyone says he is coming for Harry.",
            },
            SeedBook {
                title: "Harry Potter and the Goblet of Fire",
                year: 2000,
                summary: "Harry is entered into a deadly tournament he never signed up for.",
            },
            SeedBook {
                title: "Harry Potter and the Order of the Phoenix",
                year: 2003,
                summary: "Voldemort is back, the Ministry denies it, and Hogwarts gets a new teacher who hates questions.",
            },
            SeedBook {
                title: "Harry Potter and the Half-Blood Prince",
                year: 2005,
                summary: "Private lessons with Dumbledore dig into Voldemort's past, and a used textbook knows too much.",
            },
            SeedBook {
                title: "Harry Potter and the Deathly Hallows",
                year: 2007,
                summary: "No school this year: Harry, Ron and Hermione hunt the Horcruxes across a fallen Britain.",
            },
        ],
    },
    SeedAuthor {
        name: "Suzanne Collins",
        bio: "American television writer and author of The Hunger Games trilogy.",
        books: &[
            SeedBook {
                title: "The Hunger Games",
                year: 2008,
                summary: "Katniss volunteers in her sister's place for a televised fight to the death.",
            },
            SeedBook {
                title: "Catching Fire",
                year: 2009,
                summary: "The victors' tour sparks rebellion, and the Capitol sends Katniss back into the arena.",
            },
            SeedBook {
                title: "Mockingjay",
                year: 2010,
                summary: "District 13 wants Katniss as the face of the revolution, whether she likes it or not.",
            },
        ],
    },
    SeedAuthor {
        name: "Frank Herbert",
        bio: "Journalist turned novelist whose desert planet Arrakis reshaped science fiction.",
        books: &[
            SeedBook {
                title: "Dune",
                year: 1965,
                summary: "House Atreides takes over the spice planet Arrakis, and walks into a trap.",
            },
            SeedBook {
                title: "Dune Messiah",
                year: 1969,
                summary: "Paul rules an empire waging holy war in his name, and sees no way to stop it.",
            },
            SeedBook {
                title: "Children of Dune",
                year: 1976,
                summary: "Paul's twins inherit his visions and a desert that is turning green.",
            },
        ],
    },
];

/// Cover images live in `public/covers/<title-slug>.jpg` (from Open Library).
const COVERS_DIR: &str = "/covers";

const SEED_REVIEWS: &[SeedReview] = &[
    SeedReview {
        title: "The Fellowship of the Ring",
        rating: 5,
        body: "Slow to start, then impossible to leave. The Mines of Moria chapter alone is worth it.",
    },
    SeedReview {
        title: "Foundation",
        rating: 4,
        body: "Ideas first, characters second, but what ideas.",
    },
    SeedReview {
        title: "The Left Hand of Darkness",
        rating: 5,
        body: "The crossing of the ice is one of the best journeys in fiction.",
    },
    SeedReview {
        title: "Dune",
        rating: 5,
        body: "Politics, ecology and religion in one desert. Reread it every few years.",
    },
    SeedReview {
        title: "Harry Potter and the Prisoner of Azkaban",
        rating: 4,
        body: "The one where the series grows up. Best twist of the seven.",
    },
];

/// Seed the catalog plus one account per role. Every password is `password`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Uma User",
        email: "user@example.com",
    })
    .await?;

    create!(User::factory() {
        name: "Ada Admin",
        email: "admin@example.com",
        role: Role::Admin,
    })
    .await?;

    for seed in CATALOG {
        let author = create!(Author {
            name: seed.name,
            bio: Some(seed.bio),
        })
        .await?;

        for book in seed.books {
            create!(Book {
                author_id: author.id,
                title: book.title,
                summary: Some(book.summary),
                published_year: Some(book.year),
                cover_url: Some(format!("{COVERS_DIR}/{}.jpg", book.title.ascii().slug())),
            })
            .await?;
        }
    }

    for review in SEED_REVIEWS {
        let book = Book::query()
            .filter(Book::title.eq(review.title))
            .first_or_fail()
            .await?;

        create!(Review {
            book_id: book.id,
            user_id: user.id,
            rating: review.rating,
            body: review.body,
        })
        .await?;
    }

    Ok(())
}
