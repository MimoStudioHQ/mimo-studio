//! Project workspace paths and export naming (§7).

use mimo_studio::paths;

#[test]
fn project_exports_dir_under_workspace() {
    let ws = paths::project_dir("my_board");
    let exports = paths::project_exports_dir(&ws);
    assert!(exports.starts_with(&ws));
    assert!(exports.ends_with("exports"));
}

#[test]
fn dated_export_filename_includes_timestamp() {
    let name = mimo_studio::services::export_service::dated_filename("My Design", "pdf");
    assert!(name.starts_with("My_Design_"));
    assert!(name.ends_with(".pdf"));
    assert!(name.len() > "My_Design_.pdf".len());
}

#[test]
fn slugify_produces_stable_folder_name() {
    assert_eq!(paths::slugify_name("My Board!"), "my_board");
}

#[tokio::test]
async fn delete_design_cascades_document() {
    if !mimo_studio::test_support::database_integration_tests_enabled() {
        return;
    }
    mimo_studio::test_support::with_timeout(async {
        let pool = mimo_studio::test_support::test_pool().await?;
        let user = mimo_studio::store::account::create_user(
            &pool,
            &format!("delete-design-{}@mimo-studio.local", uuid::Uuid::new_v4()),
            "hash",
            Some("Delete Design"),
        )
        .await?;
        mimo_studio::store::projects::ensure_default_workspace(&pool).await?;
        let design = mimo_studio::store::designs::create(
            &pool,
            mimo_studio::models::CreateDesign {
                name: "Delete me".into(),
                description: None,
                project_id: None,
            },
            user.id,
        )
        .await?;
        let doc = mimo_studio::models::SchematicDocument::empty();
        mimo_studio::store::schematic_document::upsert(&pool, design.id, &doc).await?;

        let deleted = mimo_studio::store::designs::delete(&pool, design.id, user.id).await?;
        assert_eq!(deleted.id, design.id);
        assert!(mimo_studio::store::designs::get(&pool, design.id).await.is_err());
        assert!(mimo_studio::store::schematic_document::get(&pool, design.id)
            .await?
            .is_none());
        Ok(())
    })
    .await
    .expect("delete_design_cascades_document");
}

#[tokio::test]
async fn delete_project_removes_project_designs_first() {
    if !mimo_studio::test_support::database_integration_tests_enabled() {
        return;
    }
    mimo_studio::test_support::with_timeout(async {
        let pool = mimo_studio::test_support::test_pool().await?;
        let user = mimo_studio::store::account::create_user(
            &pool,
            &format!("delete-project-{}@mimo-studio.local", uuid::Uuid::new_v4()),
            "hash",
            Some("Delete Project"),
        )
        .await?;
        let project = mimo_studio::store::projects::create(
            &pool,
            mimo_studio::models::CreateProject {
                name: "Throwaway project".into(),
            },
        )
        .await?;
        for idx in 1..=2 {
            mimo_studio::store::designs::create(
                &pool,
                mimo_studio::models::CreateDesign {
                    name: format!("Design {idx}"),
                    description: None,
                    project_id: Some(project.id),
                },
                user.id,
            )
            .await?;
        }

        let result = mimo_studio::store::projects::delete_with_designs(&pool, project.id).await?;
        assert_eq!(result.project.id, project.id);
        assert_eq!(result.design_count, 2);
        assert!(mimo_studio::store::projects::get(&pool, project.id)
            .await
            .is_err());
        let rows = mimo_studio::store::designs::list_for_project(&pool, project.id, user.id, 10).await?;
        assert!(rows.is_empty());
        let _ = std::fs::remove_dir_all(&project.workspace_path);
        Ok(())
    })
    .await
    .expect("delete_project_removes_project_designs_first");
}
