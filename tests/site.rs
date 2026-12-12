use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::Puzzle;

fn app_hiding_inputs() -> Application {
    app::testing::configure().with_env("AOC_SHOW_INPUTS", "false").create()
}

#[laravel::test]
async fn the_index_lists_every_day_with_its_saved_answers(app: Application) -> laravel::Result<()> {
    create!(Puzzle {
        day: 1_u8,
        input: "57\n57\n",
        part_one: Some("186276".to_owned())
    })
    .await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Days/Index")
        .has_count("days", 12)
        .equals("days.0.day", 1)
        .equals("days.0.partOne", "186276")
        .equals("days.0.partsSolved", 2)
        .equals("days.1.partOne", None::<String>);

    Ok(())
}

#[laravel::test]
async fn a_day_shows_its_answers_input_and_lesson(app: Application) -> laravel::Result<()> {
    create!(Puzzle {
        day: 1_u8,
        input: "57\n57\n",
        part_one: Some("186276".to_owned())
    })
    .await?;

    app.get("/days/1")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Days/Show")
        .equals("partOne", "186276")
        .equals("input", "57\n57\n")
        .equals("inputStats.lines", 2)
        .equals("inputsHidden", false)
        .equals("title", "Dusty Shed")
        .satisfies("lessonHtml", |html: String| html.contains("<h2>The algorithm</h2>"))
        .equals("next", 2);

    Ok(())
}

#[laravel::test(app = app_hiding_inputs)]
async fn inputs_stay_out_of_the_page_when_hidden(app: Application) -> laravel::Result<()> {
    create!(Puzzle {
        day: 1_u8,
        input: "secret puzzle input",
        part_one: None::<String>
    })
    .await?;

    app.get("/days/1")
        .await
        .assert_ok()
        .assert_dont_see("secret puzzle input")
        .assert_inertia()
        .equals("inputsHidden", true)
        .satisfies("input", |input: Option<String>| input.is_none())
        .equals("inputStats.lines", 1);

    Ok(())
}

#[laravel::test]
async fn days_outside_the_calendar_are_not_found(app: Application) {
    app.get("/days/13").await.assert_not_found();
    app.get("/days/0").await.assert_not_found();
}

#[laravel::test]
async fn the_export_has_answers_and_lessons_but_never_inputs(app: Application) -> laravel::Result<()> {
    create!(Puzzle {
        day: 1_u8,
        input: "private puzzle input\n",
        part_one: Some("186276".to_owned())
    })
    .await?;
    let path = std::env::temp_dir().join(format!("aoc-export-{}.json", std::process::id()));

    app.command_args(["site:export", "--output", path.to_str().unwrap()])
        .await
        .assert_successful();

    let json = tokio::fs::read_to_string(&path).await?;
    tokio::fs::remove_file(&path).await?;
    let export: serde_json::Value = serde_json::from_str(&json)?;

    assert!(!json.contains("private puzzle input"));
    assert_eq!(export["days"].as_array().unwrap().len(), 12);
    assert_eq!(export["days"][0]["partOne"], "186276");
    assert_eq!(export["days"][0]["title"], "Dusty Shed");
    assert_eq!(export["days"][0]["inputStats"]["lines"], 1);
    assert!(
        export["days"][0]["lessonHtml"]
            .as_str()
            .unwrap()
            .contains("<h2>The algorithm</h2>")
    );
    assert_eq!(export["days"][1]["partOne"], serde_json::Value::Null);

    Ok(())
}
