use laravel::model::{create, model, update};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXAM_GLOBAL_KEY: &str = "exam_global";

#[model]
pub struct Setting {
    pub id: Uuid,
    pub key: String,
    pub group_name: String,
    pub value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExamGlobalSettings {
    pub token_ttl_seconds: u32,
    pub default_max_tab_leaves: u8,
    pub welcome_message: String,
    pub finish_message: String,
}

impl Default for ExamGlobalSettings {
    fn default() -> Self {
        Self {
            token_ttl_seconds: 900,
            default_max_tab_leaves: 3,
            welcome_message: "Selamat datang di portal ujian DiniyahCBT. Bacalah doa sebelum mengerjakan soal dan perhatikan sisa waktu pada panel atas.".to_owned(),
            finish_message: "Alhamdulillah, jawaban Anda telah tersimpan ke server. Silakan tutup ruang ujian sesuai arahan pengawas.".to_owned(),
        }
    }
}

impl Setting {
    pub async fn exam_global() -> laravel::Result<ExamGlobalSettings> {
        let Some(row) = Self::first_where(Self::key.eq(EXAM_GLOBAL_KEY)).await? else {
            return Ok(ExamGlobalSettings::default());
        };

        Ok(serde_json::from_value(row.value).unwrap_or_default())
    }

    pub async fn upsert_exam_global(settings: &ExamGlobalSettings) -> laravel::Result<Self> {
        let value = serde_json::to_value(settings)?;

        if let Some(mut existing) = Self::first_where(Self::key.eq(EXAM_GLOBAL_KEY)).await? {
            update!(existing {
                group_name: "exam",
                value,
            })
            .await?;
            return Ok(existing);
        }

        create!(Setting {
            key: EXAM_GLOBAL_KEY,
            group_name: "exam",
            value,
        })
        .await
    }
}
