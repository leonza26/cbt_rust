use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Setting, Student};

pub async fn index(Authenticated(student): Authenticated<Student>) -> laravel::Result<Page> {
    let student = Student::query()
        .with((Student::religion, Student::department))
        .find_or_fail(student.id)
        .await?;

    let exam_global = Setting::exam_global().await?;

    Ok(inertia::render(
        "Exam/Portal",
        props! {
            student => student,
            welcomeMessage => exam_global.welcome_message,
        },
    ))
}
