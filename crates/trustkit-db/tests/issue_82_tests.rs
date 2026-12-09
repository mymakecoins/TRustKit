// Dedicated unit and edge-case tests for row_mappers.rs and migrations.rs (Issue #82 / TASK-001).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use rusqlite::{Connection, OpenFlags, params};
use tempfile::tempdir;
use trustkit_core::entities::{
    ArtifactCategory, CycleStatus, EvidenceKind, GateStage, GateVerdict, MethodologyProfile,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::special_cases::{
    BoardColumn, ContractUnlockState, IssueLinkage, SpecLockState, TddLifecycleState,
    WorktreeAllocation,
};
use trustkit_db::migrations::initialize_database;
use trustkit_db::row_mappers::{
    json_to_string_list, map_row_to_artifact_seal, map_row_to_atomic_task, map_row_to_cycle,
    map_row_to_evidence, parse_board_column, string_list_to_json,
};

#[test]
fn test_parse_board_column_all_variants_and_fallbacks() {
    let cases = [
        ("Backlog", BoardColumn::Backlog),
        ("Todo", BoardColumn::Todo),
        ("Planning", BoardColumn::Planning),
        ("In progress", BoardColumn::InProgress),
        ("In review", BoardColumn::InReview),
        ("Ready for test", BoardColumn::ReadyForTest),
        ("Testing", BoardColumn::Testing),
        ("Done", BoardColumn::Done),
        ("Blocked", BoardColumn::Blocked),
        ("", BoardColumn::Blocked),
        ("UNLINKED_LOCAL_CYCLE", BoardColumn::Blocked),
        ("backlog", BoardColumn::Blocked),
        ("InProgress", BoardColumn::Blocked),
        ("UnknownColumn", BoardColumn::Blocked),
    ];

    for (raw, expected) in cases {
        assert_eq!(parse_board_column(raw), expected, "column input: {raw}");
    }
}

#[test]
fn test_string_list_json_roundtrip_and_edge_cases() {
    assert_eq!(string_list_to_json(&[]), "[]");
    assert!(json_to_string_list("[]").is_empty());
    assert!(json_to_string_list("").is_empty());
    assert!(json_to_string_list("[ ]").is_empty());
    assert!(json_to_string_list("[\"\", \"\"]").is_empty());
    assert_eq!(json_to_string_list("[\"  \"]"), vec!["  ".to_string()]);

    let single = vec!["crates/trustkit-db/src/row_mappers.rs".to_string()];
    let single_json = string_list_to_json(&single);
    assert_eq!(single_json, "[\"crates/trustkit-db/src/row_mappers.rs\"]");
    assert_eq!(json_to_string_list(&single_json), single);

    let multiple = vec!["a.rs".to_string(), "b.rs".to_string(), "c.rs".to_string()];
    let multi_json = string_list_to_json(&multiple);
    assert_eq!(multi_json, "[\"a.rs\",\"b.rs\",\"c.rs\"]");
    assert_eq!(json_to_string_list(&multi_json), multiple);

    let quoted = vec!["say \"ok\"".to_string()];
    assert_eq!(string_list_to_json(&quoted), "[\"say \\\"ok\\\"\"]");

    assert_eq!(
        json_to_string_list("[ \"first\" , \"second\" , ]"),
        vec!["first".to_string(), "second".to_string()]
    );
    assert_eq!(
        json_to_string_list("alpha, beta"),
        vec!["alpha".to_string(), "beta".to_string()]
    );
}

#[test]
fn test_map_row_to_cycle_linked_frozen_and_structured() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");
    let cycle = conn
        .query_row(
            "SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20",
            params![
                "issue-82-cycle",
                "LINKED_ISSUE",
                82i64,
                "https://github.com/org/repo/issues/82",
                "PVT_board_1",
                "PVTI_item_82",
                "In review",
                "STRUCTURED_SDD",
                5i64,
                "CERTIFIED",
                2i64,
                "docs/specs/issue-82",
                "docs/specs/issue-82/spec.md",
                "FROZEN",
                "deadbeef".repeat(8),
                "feat/issue-82",
                "abc1234",
                "[\"Cargo.lock\",\"README.md\"]",
                "2026-12-09T00:00:00Z",
                "2026-12-09T01:00:00Z",
            ],
            map_row_to_cycle,
        )
        .expect("map linked cycle row");

    assert_eq!(cycle.cycle_id, "issue-82-cycle");
    assert_eq!(
        cycle.issue_linkage,
        IssueLinkage::LinkedIssue {
            issue_number: 82,
            issue_url: "https://github.com/org/repo/issues/82".to_string(),
            project_board_id: "PVT_board_1".to_string(),
            project_item_id: "PVTI_item_82".to_string(),
            board_column: BoardColumn::InReview,
        }
    );
    assert_eq!(
        cycle.methodology_profile,
        MethodologyProfile::StructuredSdd {
            feature_dir: "docs/specs/issue-82".to_string(),
        }
    );
    assert_eq!(cycle.current_gate, GateStage::Gate5GauntletCleared);
    assert_eq!(cycle.lifecycle_status, CycleStatus::Certified);
    assert_eq!(cycle.gauntlet_attempt, 2);
    assert_eq!(
        cycle.spec_seal_state,
        SpecLockState::Frozen {
            spec_path: "docs/specs/issue-82/spec.md".to_string(),
            blake3_digest: "deadbeef".repeat(8),
        }
    );
    assert_eq!(
        cycle.pre_existing_dirty_files,
        vec!["Cargo.lock".to_string(), "README.md".to_string()]
    );
}

#[test]
fn test_map_row_to_cycle_unlinked_and_fallback_values() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");
    let cases = [
        (
            "ACTIVE",
            CycleStatus::Active,
            0i64,
            GateStage::Gate0Discovery,
        ),
        (
            "PAUSED",
            CycleStatus::Paused,
            3i64,
            GateStage::Gate3WavePlanned,
        ),
        (
            "CIRCUIT_BREAKER_TRIPPED",
            CycleStatus::CircuitBreakerTripped,
            6i64,
            GateStage::Gate6Certified,
        ),
        (
            "MERGED",
            CycleStatus::Merged,
            99i64,
            GateStage::Gate0Discovery,
        ),
        (
            "UNEXPECTED_STATE",
            CycleStatus::Merged,
            -1i64,
            GateStage::Gate0Discovery,
        ),
    ];

    for (status_raw, expected_status, gate_raw, expected_gate) in cases {
        let cycle = conn
            .query_row(
                "SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20",
                params![
                    "local-slug",
                    "UNLINKED_LOCAL_CYCLE",
                    0i64,
                    "UNLINKED_LOCAL_CYCLE",
                    "UNLINKED_LOCAL_CYCLE",
                    "UNLINKED_LOCAL_CYCLE",
                    "UNLINKED_LOCAL_CYCLE",
                    "STANDARD_GAUNTLET_V2",
                    gate_raw,
                    status_raw,
                    0i64,
                    "specs/local",
                    "specs/local/spec.md",
                    "DRAFT_UNVERIFIED",
                    "UNSEALED_DRAFT",
                    "develop",
                    "000000",
                    "[]",
                    "2026-12-09T00:00:00Z",
                    "2026-12-09T00:00:00Z",
                ],
                map_row_to_cycle,
            )
            .expect("map unlinked cycle row");

        assert_eq!(
            cycle.issue_linkage,
            IssueLinkage::UnlinkedLocalCycle {
                directory_slug: "local-slug".to_string(),
            }
        );
        assert_eq!(
            cycle.methodology_profile,
            MethodologyProfile::StandardGauntletV2
        );
        assert_eq!(cycle.lifecycle_status, expected_status);
        assert_eq!(cycle.current_gate, expected_gate);
        assert_eq!(cycle.spec_seal_state, SpecLockState::DraftUnverified);
        assert!(cycle.pre_existing_dirty_files.is_empty());
    }
}

#[test]
fn test_map_row_to_cycle_rejects_null_wrong_type_and_missing_columns() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");

    let null_err = conn.query_row(
        "SELECT NULL, 'UNLINKED_LOCAL_CYCLE', 0, '', '', '', '', 'STANDARD_GAUNTLET_V2', 0, 'ACTIVE', 0, '', '', 'DRAFT_UNVERIFIED', '', '', '', '[]', '', ''",
        [],
        map_row_to_cycle,
    );
    assert!(null_err.is_err());

    let type_err = conn.query_row(
        "SELECT 'c1', 'LINKED_ISSUE', 'not-a-number', '', '', '', '', 'STANDARD_GAUNTLET_V2', 0, 'ACTIVE', 0, '', '', 'DRAFT_UNVERIFIED', '', '', '', '[]', '', ''",
        [],
        map_row_to_cycle,
    );
    assert!(type_err.is_err());

    let missing_col_err =
        conn.query_row("SELECT 'c1', 'UNLINKED_LOCAL_CYCLE'", [], map_row_to_cycle);
    assert!(missing_col_err.is_err());
}

#[test]
fn test_map_row_to_artifact_seal_variants_and_errors() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");
    let categories = [
        ("SPEC", ArtifactCategory::Spec),
        ("CONSTITUTION", ArtifactCategory::Constitution),
        ("PRE_EXISTING_TEST", ArtifactCategory::PreExistingTest),
        (
            "FOREIGN_ISSUE_EVIDENCE",
            ArtifactCategory::ForeignIssueEvidence,
        ),
        ("UNKNOWN_CAT", ArtifactCategory::ForeignIssueEvidence),
    ];

    for (cat_raw, expected_cat) in categories {
        let seal = conn
            .query_row(
                "SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8",
                params![
                    7i64,
                    "cycle-82",
                    "docs/spec.md",
                    cat_raw,
                    "a".repeat(64),
                    12i64,
                    "UNLOCKED_BY_HUMAN",
                    "Approved spec amendment",
                ],
                map_row_to_artifact_seal,
            )
            .expect("map unlocked seal");
        assert_eq!(seal.seal_id, 7);
        assert_eq!(seal.artifact_category, expected_cat);
        assert_eq!(seal.ast_assertion_count, 12);
        assert_eq!(
            seal.contract_unlock_state,
            ContractUnlockState::UnlockedByHuman {
                justification: "Approved spec amendment".to_string(),
            }
        );
    }

    let sealed = conn
        .query_row(
            "SELECT 1, 'cycle-82', 'AGENTS.md', 'CONSTITUTION', 'digest', 0, 'SEALED', 'NONE'",
            [],
            map_row_to_artifact_seal,
        )
        .expect("map sealed artifact");
    assert_eq!(sealed.contract_unlock_state, ContractUnlockState::Sealed);

    let null_err = conn.query_row(
        "SELECT 1, 'cycle-82', NULL, 'SPEC', 'digest', 0, 'SEALED', 'NONE'",
        [],
        map_row_to_artifact_seal,
    );
    assert!(null_err.is_err());

    let type_err = conn.query_row(
        "SELECT 'nan', 'cycle-82', 'f.rs', 'SPEC', 'digest', 0, 'SEALED', 'NONE'",
        [],
        map_row_to_artifact_seal,
    );
    assert!(type_err.is_err());
}

#[test]
fn test_map_row_to_atomic_task_states_worktree_variants_and_errors() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");

    let tdd_cases = [
        ("AWAITING_RED_PHASE", TddLifecycleState::AwaitingRedPhase),
        (
            "RED_VERIFIED",
            TddLifecycleState::RedVerified {
                failing_evidence_id: 11,
            },
        ),
        (
            "GREEN_VERIFIED",
            TddLifecycleState::GreenVerified {
                red_evidence_id: 11,
                green_evidence_id: 22,
            },
        ),
        (
            "COMMITTED",
            TddLifecycleState::Committed {
                commit_sha: "abc999".to_string(),
            },
        ),
        ("UNKNOWN_TDD", TddLifecycleState::AwaitingRedPhase),
    ];

    for (tdd_raw, expected_tdd) in tdd_cases {
        let task = conn
            .query_row(
                "SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13",
                params![
                    "cycle-82",
                    "TASK-001",
                    "Edge case tests",
                    "CORE",
                    1i64,
                    "[\"TASK-000\"]",
                    "[\"crates/trustkit-db/tests/issue_82_tests.rs\"]",
                    "crates/trustkit-db/tests/issue_82_tests.rs",
                    tdd_raw,
                    11i64,
                    22i64,
                    "PROVISIONED:/tmp/wt:worktree/TASK-001:develop",
                    "abc999",
                ],
                map_row_to_atomic_task,
            )
            .expect("map atomic task");

        assert_eq!(task.tdd_lifecycle_state, expected_tdd);
        assert_eq!(task.depends_on, vec!["TASK-000".to_string()]);
        assert_eq!(
            task.worktree_allocation,
            WorktreeAllocation::Provisioned {
                worktree_path: "/tmp/wt".to_string(),
                branch_name: "worktree/TASK-001".to_string(),
                base_branch: "develop".to_string(),
            }
        );
    }

    let wt_cases = [
        (
            "PROVISIONED:/tmp/wt2:branch2",
            WorktreeAllocation::Provisioned {
                worktree_path: "/tmp/wt2".to_string(),
                branch_name: "branch2".to_string(),
                base_branch: String::new(),
            },
        ),
        (
            "PROVISIONED:/tmp/wt_only",
            WorktreeAllocation::Provisioned {
                worktree_path: "/tmp/wt_only".to_string(),
                branch_name: String::new(),
                base_branch: String::new(),
            },
        ),
        (
            "MERGED:deadbeef1234",
            WorktreeAllocation::MergedAndPruned {
                commit_sha: "deadbeef1234".to_string(),
            },
        ),
        ("NOT_PROVISIONED", WorktreeAllocation::NotProvisioned),
    ];

    for (wt_raw, expected_wt) in wt_cases {
        let task = conn
            .query_row(
                "SELECT 'c1', 'T1', 'Title', 'CORE', 2, '[]', '[]', 't.rs', 'AWAITING_RED_PHASE', 0, 0, ?1, 'UNCOMMITTED'",
                params![wt_raw],
                map_row_to_atomic_task,
            )
            .expect("map worktree variant");
        assert_eq!(task.worktree_allocation, expected_wt);
        assert_eq!(task.wave_index, 2);
        assert!(task.depends_on.is_empty());
        assert!(task.expected_files.is_empty());
    }

    let null_err = conn.query_row(
        "SELECT 'c1', 'T1', 'Title', 'CORE', NULL, '[]', '[]', 't.rs', 'AWAITING_RED_PHASE', 0, 0, 'NOT_PROVISIONED', 'UNCOMMITTED'",
        [],
        map_row_to_atomic_task,
    );
    assert!(null_err.is_err());

    let missing_err = conn.query_row("SELECT 'c1', 'T1'", [], map_row_to_atomic_task);
    assert!(missing_err.is_err());
}

#[test]
fn test_map_row_to_evidence_all_variants_and_errors() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");

    let kinds = [
        ("CMD_EXEC", EvidenceKind::CmdExec),
        ("AST_AUDIT", EvidenceKind::AstAudit),
        ("BOARD_SYNC", EvidenceKind::BoardSync),
        ("SPEC_SEAL", EvidenceKind::SpecSeal),
        ("CODE_REVIEW", EvidenceKind::CodeReview),
        ("SECURITY_REVIEW", EvidenceKind::SecurityReview),
        ("CRITIC_VERDICT", EvidenceKind::CriticVerdict),
        ("UNKNOWN_KIND", EvidenceKind::CriticVerdict),
    ];
    let verdicts = [
        ("PASS", GateVerdict::Pass),
        ("FAIL", GateVerdict::Fail),
        ("INFO", GateVerdict::Info),
        ("BLOCKED", GateVerdict::Blocked),
        ("UNKNOWN_VERDICT", GateVerdict::Blocked),
    ];

    for ((kind_raw, expected_kind), (verdict_raw, expected_verdict)) in
        kinds.iter().zip(verdicts.iter().cycle())
    {
        let ev = conn
            .query_row(
                "SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14",
                params![
                    42i64,
                    "cycle-82",
                    4i64,
                    1i64,
                    "BUILDER",
                    *kind_raw,
                    "cargo test -p trustkit-db",
                    -1i64,
                    125i64,
                    "stdout tail",
                    "stderr tail",
                    "f".repeat(64),
                    *verdict_raw,
                    "2026-12-09T02:00:00Z",
                ],
                map_row_to_evidence,
            )
            .expect("map execution evidence");

        assert_eq!(ev.evidence_id, 42);
        assert_eq!(ev.gate_stage, GateStage::Gate4TasksImplemented);
        assert_eq!(ev.gauntlet_attempt, 1);
        assert_eq!(ev.evidence_kind, *expected_kind);
        assert_eq!(ev.exit_code, -1);
        assert_eq!(ev.duration_ms, 125);
        assert_eq!(ev.verdict, *expected_verdict);
    }

    let fallback_gate_ev = conn
        .query_row(
            "SELECT 1, 'c1', 99, 0, 'SYS', 'CMD_EXEC', 'cmd', 0, 5, '', '', 'digest', 'PASS', 'now'",
            [],
            map_row_to_evidence,
        )
        .expect("map out-of-range gate evidence");
    assert_eq!(fallback_gate_ev.gate_stage, GateStage::Gate0Discovery);

    let type_err = conn.query_row(
        "SELECT 1, 'c1', 0, 0, 'SYS', 'CMD_EXEC', 'cmd', 'bad_exit', 5, '', '', 'digest', 'PASS', 'now'",
        [],
        map_row_to_evidence,
    );
    assert!(type_err.is_err());

    let null_err = conn.query_row(
        "SELECT 1, 'c1', 0, 0, 'SYS', 'CMD_EXEC', 'cmd', 0, 5, NULL, '', 'digest', 'PASS', 'now'",
        [],
        map_row_to_evidence,
    );
    assert!(null_err.is_err());
}

#[test]
fn test_migrations_clean_db_creates_all_tables_indexes_pragmas_and_constraints() {
    let dir = tempdir().expect("create tempdir");
    let db_path = dir.path().join("clean_migrations.db");
    let conn = Connection::open(&db_path).expect("open clean file db");

    initialize_database(&conn).expect("initialize clean database");

    let journal_mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .expect("read journal_mode");
    assert_eq!(journal_mode.to_lowercase(), "wal");

    let foreign_keys: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .expect("read foreign_keys");
    assert_eq!(foreign_keys, 1);

    let busy_timeout: i64 = conn
        .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
        .expect("read busy_timeout");
    assert_eq!(busy_timeout, 5000);

    let mut tbl_stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .expect("prepare table query");
    let tables: Vec<String> = tbl_stmt
        .query_map([], |r| r.get(0))
        .expect("query tables")
        .map(|r| r.expect("table name"))
        .collect();

    for expected_table in [
        "sdd_cycles",
        "artifact_seals",
        "traceability_links",
        "atomic_tasks",
        "execution_evidences",
        "knowledge_pages_fts",
        "knowledge_wiki_links",
        "structural_graph_manifests",
        "structural_graph_nodes",
        "structural_graph_edges",
        "milestones",
        "milestone_features",
    ] {
        assert!(
            tables.contains(&expected_table.to_string()),
            "missing table {expected_table}"
        );
    }

    let mut idx_stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='index' ORDER BY name")
        .expect("prepare index query");
    let indexes: Vec<String> = idx_stmt
        .query_map([], |r| r.get(0))
        .expect("query indexes")
        .map(|r| r.expect("index name"))
        .collect();

    for expected_idx in [
        "idx_evidences_cycle_gate",
        "idx_traceability_cycle",
        "idx_wiki_links_target",
        "idx_graph_nodes_file",
        "idx_graph_nodes_layer",
        "idx_graph_edges_source",
        "idx_graph_edges_target",
        "idx_graph_edges_file",
        "idx_milestones_plan",
        "idx_milestones_status",
        "idx_features_milestone",
        "idx_features_status",
    ] {
        assert!(
            indexes.contains(&expected_idx.to_string()),
            "missing index {expected_idx}"
        );
    }

    let bad_gate = conn.execute(
        "INSERT INTO sdd_cycles (cycle_id, issue_linkage_kind, methodology_profile, current_gate, lifecycle_status, spec_dir, spec_file_path, work_branch, base_commit_sha)
         VALUES ('c1', 'UNLINKED_LOCAL_CYCLE', 'STANDARD_GAUNTLET_V2', 7, 'ACTIVE', 'dir', 'spec.md', 'main', 'sha')",
        [],
    );
    assert!(bad_gate.is_err());

    let fk_err = conn.execute(
        "INSERT INTO atomic_tasks (cycle_id, task_id, title, architectural_layer, wave_index, target_test_file)
         VALUES ('nonexistent-cycle', 'TASK-001', 'T', 'CORE', 1, 'tests/t.rs')",
        [],
    );
    assert!(fk_err.is_err());
}

#[test]
fn test_migrations_idempotent_on_already_migrated_populated_database() {
    let conn = Connection::open_in_memory().expect("open in-memory sqlite");
    initialize_database(&conn).expect("first migration pass");

    conn.execute(
        "INSERT INTO sdd_cycles (cycle_id, issue_linkage_kind, methodology_profile, current_gate, lifecycle_status, spec_dir, spec_file_path, work_branch, base_commit_sha)
         VALUES ('cycle-82', 'LINKED_ISSUE', 'STRUCTURED_SDD', 4, 'ACTIVE', 'docs/specs/issue-82', 'docs/specs/issue-82/spec.md', 'worktree/TASK-001', 'abc123')",
        [],
    )
    .expect("seed sdd_cycles row");

    conn.execute(
        "INSERT INTO atomic_tasks (cycle_id, task_id, title, architectural_layer, wave_index, target_test_file)
         VALUES ('cycle-82', 'TASK-001', 'DB tests', 'CORE', 1, 'crates/trustkit-db/tests/issue_82_tests.rs')",
        [],
    )
    .expect("seed atomic_tasks row");

    conn.execute(
        "INSERT INTO milestones (milestone_id, plan_id, sequence_index, title, slug, file_path, goal, status)
         VALUES ('M1', 'PLAN-1', 1, 'Core', 'core', 'docs/m1.md', 'Goal', 'InProgress')",
        [],
    )
    .expect("seed milestones row");

    initialize_database(&conn).expect("second migration pass must be idempotent");
    initialize_database(&conn).expect("third migration pass must be idempotent");

    let cycle_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sdd_cycles WHERE cycle_id = 'cycle-82'",
            [],
            |r| r.get(0),
        )
        .expect("count cycles");
    let task_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM atomic_tasks WHERE cycle_id = 'cycle-82' AND task_id = 'TASK-001'",
            [],
            |r| r.get(0),
        )
        .expect("count tasks");
    let milestone_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM milestones WHERE milestone_id = 'M1'",
            [],
            |r| r.get(0),
        )
        .expect("count milestones");

    assert_eq!(cycle_count, 1);
    assert_eq!(task_count, 1);
    assert_eq!(milestone_count, 1);
}

#[test]
fn test_migrations_returns_infrastructure_fault_on_read_only_connection() {
    let dir = tempdir().expect("create tempdir");
    let db_path = dir.path().join("readonly.db");
    {
        let rw = Connection::open(&db_path).expect("create empty db file");
        rw.execute_batch("CREATE TABLE sentinel (id INTEGER PRIMARY KEY);")
            .expect("flush empty file");
    }

    let ro = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("open read-only connection");
    let err = initialize_database(&ro).expect_err("read-only migration must fail");

    match err {
        DomainViolation::InfrastructureBoundaryFault { subsystem, details } => {
            assert_eq!(subsystem, "sqlite_migrations");
            assert!(details.contains("Failed initializing database schema"));
        }
        other => panic!("expected InfrastructureBoundaryFault, got {other:?}"),
    }
}
