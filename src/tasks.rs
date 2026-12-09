pub struct TasksClient {
    http: reqwest::blocking::Client,
    access_token: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskList {
    pub kind: String,
    pub id: String,
    pub etag: String,
    pub title: String,
    pub updated: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskListsList {
    pub kind: String,
    pub etag: String,
    pub next_page_token: Option<String>,
    #[serde(default)]
    pub items: Vec<TaskList>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskListsListParams<'a> {
    max_results: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<&'a str>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    pub updated: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TasksList {
    pub kind: String,
    pub etag: String,
    pub next_page_token: Option<String>,
    #[serde(default)]
    pub items: Vec<Task>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TasksListParams<'a> {
    pub max_results: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<&'a str>,
    pub show_completed: bool,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskTitlePatchBody {
    pub title: String,
}

impl TasksClient {
    pub fn new(access_token: String) -> Self {
        Self {
            http: reqwest::blocking::Client::new(),
            access_token,
        }
    }

    pub fn list_tasklists(
        &self,
        max_results: u32,
        page_token: Option<&str>,
    ) -> anyhow::Result<TaskListsList> {
        const URL: &str = "https://tasks.googleapis.com/tasks/v1/users/@me/lists";

        let response = self
            .http
            .get(URL)
            .bearer_auth(&self.access_token)
            .query(&TaskListsListParams {
                max_results,
                page_token,
            })
            .send()?
            .error_for_status()?
            .json::<TaskListsList>()?;

        Ok(response)
    }

    pub fn list_tasks(
        &self,
        tasklist: String,
        max_results: u32,
        page_token: Option<&str>,
        show_completed: bool,
    ) -> anyhow::Result<TasksList> {
        let url = format!("https://tasks.googleapis.com/tasks/v1/lists/{tasklist}/tasks");

        let response = self
            .http
            .get(url)
            .bearer_auth(&self.access_token)
            .query(&TasksListParams {
                max_results,
                page_token,
                show_completed,
            })
            .send()?
            .error_for_status()?
            .json::<TasksList>()?;

        Ok(response)
    }

    pub fn update_task_title(
        &self,
        tasklist: String,
        task: String,
        title: String,
    ) -> anyhow::Result<()> {
        let url = format!("https://tasks.googleapis.com/tasks/v1/lists/{tasklist}/tasks/{task}");

        self.http
            .patch(url)
            .bearer_auth(&self.access_token)
            .json(&TaskTitlePatchBody { title })
            .send()?
            .error_for_status()?;

        Ok(())
    }
}
