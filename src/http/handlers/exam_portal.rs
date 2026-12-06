use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Setting, Student};
use crate::services::exam_engine::eligible_schedules_for_student;

pub async fn index(
    Authenticated(student): Authenticated<Student>,
    request: Request,
) -> laravel::Result<Page> {
    let student = Student::query()
        .with((Student::religion, Student::department))
        .find_or_fail(student.id)
        .await?;

    let exam_global = Setting::exam_global().await?;
    let schedules = eligible_schedules_for_student(&student, &request).await?;

    Ok(inertia::render(
        "Exam/Portal",
        props! {
            student => student,
            welcomeMessage => exam_global.welcome_message,
            schedules => schedules,
        },
    ))
}
