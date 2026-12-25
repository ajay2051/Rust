// same concept like abstract class
pub fn trailts_result() {
    let post = SocialPost {
        username: String::from("Book Username"),
        content: String::from("Book Content"),
        reply: false,
        repost: false,
    };
    println!("1 post: {}", post.summarize());

    let article = NewsArticle {
        headline: String::from("News Headline"),
        location: String::from("News Location"),
        author: String::from("Iceburgh"),
        content: String::from("News Content"),
    };
    println!("News Article available {}", article.summarize());
    notify(&article);
}

// Defining traits
pub trait Summary {
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
}

// Implementing a trait
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{} by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

// Using traits as parameter
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}
