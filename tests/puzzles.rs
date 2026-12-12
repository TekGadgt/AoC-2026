use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::Puzzle;

fn app_with_session() -> Application {
    app::testing::configure()
        .with_env("AOC_SESSION", "secret-cookie")
        .with_env("AOC_USER_AGENT", "aoc-tests by tests@example.com")
        .create()
}

#[laravel::test]
async fn fetch_stores_an_input_read_from_a_file(app: Application) -> laravel::Result<()> {
    let path = std::env::temp_dir().join(format!("aoc-input-{}.txt", std::process::id()));
    tokio::fs::write(&path, "1 2\n3 4\n").await?;

    app.command_args(["puzzle:fetch", "3", "--file", path.to_str().unwrap()])
        .await
        .assert_successful();

    let puzzle = Puzzle::first_where(Puzzle::day.eq(3)).await?.unwrap();
    assert_eq!(puzzle.input, "1 2\n3 4\n");

    tokio::fs::remove_file(path).await?;

    Ok(())
}

#[laravel::test(app = app_with_session)]
async fn fetch_downloads_the_input_with_the_session_cookie(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("adventofcode.com/2026/day/4/input", "downloaded\n");

    app.command("puzzle:fetch 4").await.assert_successful();

    http.assert_sent(|request| {
        request.has_header("cookie", "session=secret-cookie")
            && request.has_header("user-agent", "aoc-tests by tests@example.com")
    });
    assert_eq!(
        Puzzle::first_where(Puzzle::day.eq(4)).await?.unwrap().input,
        "downloaded\n"
    );

    Ok(())
}

#[laravel::test]
async fn fetch_needs_a_session_cookie_to_download(app: Application) {
    let http = client::fake();

    app.command("puzzle:fetch 5")
        .await
        .assert_failed()
        .assert_error_output_contains("AOC_SESSION");

    http.assert_nothing_sent();
}

#[laravel::test]
async fn fetch_keeps_a_stored_input_unless_forced(app: Application) -> laravel::Result<()> {
    create!(Puzzle {
        day: 6_u8,
        input: "original"
    })
    .await?;
    let http = client::fake();

    app.command("puzzle:fetch 6").await.assert_successful();

    http.assert_nothing_sent();
    assert_eq!(Puzzle::first_where(Puzzle::day.eq(6)).await?.unwrap().input, "original");

    Ok(())
}

#[laravel::test]
async fn solve_reports_a_day_without_a_solution(app: Application) {
    app.command("solve 25")
        .await
        .assert_failed()
        .assert_error_output_contains("no solution yet");
}

#[laravel::test]
async fn answers_lists_the_saved_answers_for_every_day(app: Application) -> laravel::Result<()> {
    create!(Puzzle {
        day: 7_u8,
        input: "",
        part_one: Some("11,22".to_owned()),
        part_two: Some("33,44".to_owned())
    })
    .await?;
    create!(Puzzle {
        day: 8_u8,
        input: "",
        part_one: Some("password".to_owned())
    })
    .await?;

    app.command("puzzle:answers")
        .await
        .assert_successful()
        .assert_output_contains("11,22")
        .assert_output_contains("33,44")
        .assert_output_contains("password");

    Ok(())
}

#[laravel::test]
async fn answers_says_when_nothing_is_stored(app: Application) {
    app.command("puzzle:answers")
        .await
        .assert_successful()
        .assert_error_output_contains("No puzzles are stored yet");
}
