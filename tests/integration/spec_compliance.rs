//! Product regression tests (config, exports, BOM, document schema).

use mimo_studio::config_provider::{default_provider, ConfigProvider, FileSettingsProvider};
use mimo_studio::models::{DocumentPoint, DocumentWireSegment, SchematicDocument};
use mimo_studio::services::bom_sync;
use mimo_studio::services::pdf_export;
use mimo_studio::services::svg_export;
use uuid::Uuid;

#[test]
fn config_provider_roundtrip() {
    let s = default_provider().load_settings();
    assert!(!s.general.theme.is_empty());
    let _ = FileSettingsProvider.load_config();
}

#[test]
fn pdf_pack_and_review_plot_headers() {
    let mut doc = SchematicDocument::empty();
    doc.wire_segments.push(DocumentWireSegment {
        start_hier: None,
        end_hier: None,
        id: uuid::Uuid::new_v4(),
        sheet_id: "root".into(),
        start: DocumentPoint { x: 0.0, y: 0.0 },
        end: DocumentPoint { x: 80.0, y: 0.0 },
        net_name: Some("N".into()),
        net_id: None,
        start_pin: None,
        end_pin: None,
    });
    let pdf = pdf_export::document_to_pdf_titled(&doc, "T");
    assert!(pdf.starts_with(b"%PDF"));
    assert!(pdf.windows(2).any(|w| w == b" m" || w == b" l"));
    let pack = pdf_export::document_to_pdf_pack(&doc, "T", "mpn,qty\n", &[]);
    assert!(pack.len() > pdf.len());
    let svg = svg_export::document_to_svg(&doc);
    assert!(svg.contains("<svg"));
}

#[test]
fn document_upgrade_v1_to_v2() {
    let mut doc = SchematicDocument::empty();
    doc.schema_version = 1;
    doc.net_labels.push(mimo_studio::models::DocumentNetLabel {
        id: uuid::Uuid::new_v4(),
        sheet_id: mimo_studio::models::DEFAULT_SHEET_ID.into(),
        name: "CLK".into(),
        kind: mimo_studio::models::NetLabelKind::Local,
        position: mimo_studio::models::DocumentPoint { x: 10.0, y: 10.0 },
        orientation: mimo_studio::models::PinOrientation::Right,
    });
    let up = SchematicDocument::upgrade_to_current(doc);
    assert_eq!(up.schema_version, 2);
    assert!(up.symbols.iter().any(|s| {
        s.symbol_id
            .as_deref()
            .is_some_and(|id| id.starts_with("aux:Label_"))
    }));
}

#[test]
fn bom_diff_summary_detects_drift() {
    let lines = vec![];
    let body = mimo_studio::models::ReplaceSchematic {
        instances: vec![mimo_studio::models::SchematicInstanceInput {
            id: None,
            ref_des: "U1".into(),
            part_id: Some(uuid::Uuid::new_v4()),
            position: None,
            rotation: 0.0,
            meta: None,
        }],
        nets: vec![],
        pins: vec![],
    };
    let s = bom_sync::diff_summary(&lines, &body);
    assert!(!s.in_sync);
    insta::assert_yaml_snapshot!("bom_drift_summary", s);
}

#[test]
fn bom_sync_quantity_from_three_instances() {
    let part_id = uuid::Uuid::new_v4();
    let body = mimo_studio::models::ReplaceSchematic {
        instances: (1..=3)
            .map(|i| mimo_studio::models::SchematicInstanceInput {
                id: None,
                ref_des: format!("R{i}"),
                part_id: Some(part_id),
                position: None,
                rotation: 0.0,
                meta: None,
            })
            .collect(),
        nets: vec![],
        pins: vec![],
    };
    let proposed = mimo_studio::services::bom_sync::propose_from_schematic(&body);
    assert_eq!(proposed.len(), 1);
    assert!((proposed[0].quantity - 3.0).abs() < f64::EPSILON);
    insta::assert_yaml_snapshot!("bom_proposed_from_three_R", proposed, {
        "[].part_id" => "[uuid]",
    });
}

#[tokio::test]
async fn bom_sync_materializes_symbol_only_part_rows() {
    if !mimo_studio::test_support::database_integration_tests_enabled() {
        return;
    }
    mimo_studio::test_support::with_timeout(async {
        let pool = mimo_studio::test_support::test_pool().await?;
        let design_id = Uuid::new_v4();
        sqlx::query("INSERT INTO designs (id, name, description) VALUES ($1, $2, $3)")
            .bind(design_id)
            .bind("symbol-only BOM sync")
            .bind("regression")
            .execute(&pool)
            .await?;

        let fields = std::collections::BTreeMap::new();
        let descriptor = bom_sync::descriptor_for_symbol_only_part(
            Some("Device:R"),
            Some("10k"),
            Some("R_0603"),
            &fields,
        )
        .expect("descriptor");
        let manufacturer =
            mimo_studio::store::manufacturers::find_or_create_by_name(&pool, &descriptor.manufacturer)
                .await?;
        let part = mimo_studio::store::parts::find_or_create(
            &pool,
            manufacturer.id,
            &descriptor.mpn,
            descriptor.description,
            descriptor.package_name,
        )
        .await?;
        let schematic = mimo_studio::models::ReplaceSchematic {
            instances: vec![mimo_studio::models::SchematicInstanceInput {
                id: None,
                ref_des: "R1".into(),
                part_id: Some(part.id),
                position: None,
                rotation: 0.0,
                meta: None,
            }],
            nets: vec![],
            pins: vec![],
        };

        let proposed = bom_sync::propose_from_schematic(&schematic);
        let lines = bom_sync::to_bom_inputs(&proposed);
        let replaced = mimo_studio::store::bom::replace_validated(
            &pool,
            design_id,
            mimo_studio::models::ReplaceBom { lines },
        )
        .await?;

        assert_eq!(replaced.len(), 1);
        assert_eq!(replaced[0].part_id, part.id);
        assert_eq!(part.mpn, "Device:R 10k [R_0603]");
        Ok(())
    })
    .await
    .expect("bom_sync_materializes_symbol_only_part_rows");
}
