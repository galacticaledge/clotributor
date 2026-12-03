use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use deadpool_postgres::Pool;
#[cfg(test)]
use mockall::automock;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::Join;
use tokio_postgres::{GenericClient, types::Json};

/// Type alias to represent a DB trait object.
pub(crate) type DynDB = Arc<dyn DB + Send + Sync>;

/// Type alias to represent a json string.
type JsonString = String;

/// Type alias to represent a counter value.
type Count = i64;

/// Trait that defines some operations a DB implementation must support.
#[async_trait]
#[cfg_attr(test, automock)]
pub(crate) trait DB {
    /// Get filters that can be used when searching for issues.
    async fn get_issues_filters(&self) -> Result<JsonString>;

    /// Search issues that match the criteria provided.
    async fn search_issues(&self, input: &SearchIssuesInput) -> Result<(Count, JsonString)>;

    // Add an email to a mailing list informing of new issues
    async fn join_mailing_list(&self, input: &JoinMailingListInput) -> Result<JsonString>;

    // Add an email to a mailing list informing of new issues
    async fn leave_mailing_list(&self, input: &String) -> Result<JsonString>;
}

/// DB implementation backed by PostgreSQL.
pub(crate) struct PgDB {
    pool: Pool,
}

impl PgDB {
    /// Create a new PgDB instance.
    pub(crate) fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DB for PgDB {
    async fn get_issues_filters(&self) -> Result<JsonString> {
        let db = self.pool.get().await?;
        let filters = db
            .query_one("select get_issues_filters()::text", &[])
            .await?
            .get(0);
        Ok(filters)
    }

    async fn search_issues(&self, input: &SearchIssuesInput) -> Result<(Count, JsonString)> {
        let db = self.pool.get().await?;
        let row = db
            .query_one(
                "select total_count, issues::text from search_issues($1::jsonb)",
                &[&Json(input)],
            )
            .await?;
        let count: i64 = row.get("total_count");
        let issues: String = row.get("issues");
        Ok((count, issues))
    }

    async fn join_mailing_list(&self, input: &JoinMailingListInput) -> Result<JsonString> {
        let db = self.pool.get().await?;

        let row = db.query_opt(
            "insert into mailing_list (email, frequency) values ($1, $2)
            ON CONFLICT (email) DO UPDATE SET frequency = excluded.frequency
            WHERE mailing_list.frequency <> excluded.frequency
            RETURNING (xmax = 0) AS inserted",
            &[&input.email, &input.frequency],
        )
        .await?;

        let body = match row.map(|row| row.get::<_, bool>("inserted")) {
            Some(true) => json!({ "success": true }),
            Some(false) => json!({ "success": true, "message": "Subscription frequency updated" }),
            None => json!({ "success": false, "message": "Email is already subscribed" }),
        };

        Ok(body.to_string())
    }

    async fn leave_mailing_list(&self, email: &String) -> Result<JsonString> {
        let db = self.pool.get().await?;
        let rows_affected = db.execute(
            "delete from mailing_list where email = $1",
            &[&email],
        )
        .await?;

        let body = if rows_affected == 1 {
            json!({ "success": true })
        } else {
            json!({ "success": false, "message": "Email is not subscribed" })
        };

        return Ok(body.to_string())
   }
}

/// Query input used when searching for issues.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct SearchIssuesInput {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub sort_by: Option<String>,
    pub foundation: Option<Vec<String>>,
    pub maturity: Option<Vec<String>>,
    pub project: Option<Vec<String>>,
    pub area: Option<Vec<String>>,
    pub kind: Option<Vec<String>>,
    pub difficulty: Option<Vec<String>>,
    pub language: Option<Vec<String>>,
    pub mentor_available: Option<bool>,
    pub good_first_issue: Option<bool>,
    pub ts_query_web: Option<String>,
    pub no_linked_prs: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct JoinMailingListInput {
    pub email: String,
    pub frequency: i32,
}
