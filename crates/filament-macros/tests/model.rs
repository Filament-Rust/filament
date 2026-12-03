use filament_macros::FilamentModel;
use filament_support::{ColumnError, FilamentModel as _, order_sql, search_binding};

#[derive(FilamentModel)]
struct Post {
    title: String,
    votes: i64,
}

#[test]
fn get_set_sort_and_search_use_column_names() {
    let mut post = Post {
        title: "Hello".into(),
        votes: 3,
    };
    assert_eq!(post.get_column("title").as_deref(), Some("Hello"));
    assert_eq!(post.get_column("votes").as_deref(), Some("3"));
    assert!(post.get_column("password").is_none());

    post.set_column("votes", "10").unwrap();
    assert_eq!(post.votes, 10);
    assert!(matches!(
        post.set_column("votes", "nope"),
        Err(ColumnError::Invalid { .. })
    ));
    assert!(matches!(
        post.set_column("nope", "1"),
        Err(ColumnError::Unknown(_))
    ));

    let columns = Post::columns();
    assert_eq!(order_sql("votes", true, columns).unwrap(), "votes desc");
    let (sql, bound) = search_binding("title", "Hel", columns).unwrap();
    assert_eq!(sql, "title like ?");
    assert_eq!(bound, "%Hel%");
    assert!(search_binding("body", "x", columns).is_err());
}
