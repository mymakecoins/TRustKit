// Deterministic 3-Section Task Context Brief Entity & Compiler (TASK-001 / RN-001 / RF-001).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::entities::AtomicTask;
use crate::errors::DomainViolation;
use crate::glossary_entities::DomainGlossary;
use crate::invariants_policy::{contains_ai_trailer, contains_prohibited_emoji};
use crate::spec_entities::GherkinScenario;
use crate::spec_prompt_builder::SpecPromptBuilder;

pub const DEFAULT_TASK_BRIEF_TOKEN_BUDGET: usize = 4_000;
pub const TASK_BRIEF_FILENAME: &str = "TASK_BRIEF.md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskAstFileSlice {
    pub file_path: String,
    pub sliced_content: String,
    pub callers: Vec<String>,
    pub callees: Vec<String>,
}

impl TaskAstFileSlice {
    pub fn new(file_path: impl Into<String>, sliced_content: impl Into<String>) -> Self {
        Self {
            file_path: file_path.into(),
            sliced_content: sliced_content.into(),
            callers: Vec::new(),
            callees: Vec::new(),
        }
    }
    pub fn with_callers(mut self, callers: Vec<String>) -> Self {
        self.callers = callers;
        self
    }
    pub fn with_callees(mut self, callees: Vec<String>) -> Self {
        self.callees = callees;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskLivingMemoryNote {
    pub slug: String,
    pub title: String,
    pub snippet: String,
}

impl TaskLivingMemoryNote {
    pub fn new(
        slug: impl Into<String>,
        title: impl Into<String>,
        snippet: impl Into<String>,
    ) -> Self {
        Self {
            slug: slug.into(),
            title: title.into(),
            snippet: snippet.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskBriefInput {
    pub cycle_id: String,
    pub task_id: String,
    pub task_title: String,
    pub architectural_layer: String,
    pub spec_file: String,
    pub target_test_file: String,
    pub expected_files: Vec<String>,
    pub business_rule_id: String,
    pub functional_req_id: String,
    pub glossary: DomainGlossary,
    pub ast_slices: Vec<TaskAstFileSlice>,
    pub living_memory_notes: Vec<TaskLivingMemoryNote>,
    pub gherkin_scenarios: Vec<GherkinScenario>,
    pub red_failure_evidence: String,
    pub token_budget: usize,
}

impl TaskBriefInput {
    pub fn new(
        cycle_id: impl Into<String>,
        task_id: impl Into<String>,
        task_title: impl Into<String>,
        target_test_file: impl Into<String>,
        expected_files: Vec<String>,
    ) -> Self {
        let cid = cycle_id.into();
        let spec_file = format!("docs/specs/{cid}/spec.md");
        Self {
            cycle_id: cid,
            task_id: task_id.into(),
            task_title: task_title.into(),
            architectural_layer: "CORE".to_string(),
            spec_file,
            target_test_file: target_test_file.into(),
            expected_files,
            business_rule_id: "RN-001".to_string(),
            functional_req_id: "RF-001".to_string(),
            glossary: DomainGlossary::default(),
            ast_slices: Vec::new(),
            living_memory_notes: Vec::new(),
            gherkin_scenarios: Vec::new(),
            red_failure_evidence: String::new(),
            token_budget: DEFAULT_TASK_BRIEF_TOKEN_BUDGET,
        }
    }

    pub fn from_atomic_task(task: &AtomicTask, spec_file: impl Into<String>) -> Self {
        Self::new(
            task.cycle_id.clone(),
            task.task_id.clone(),
            task.title.clone(),
            task.target_test_file.clone(),
            task.expected_files.clone(),
        )
        .with_architectural_layer(task.architectural_layer.clone())
        .with_spec_file(spec_file)
    }

    pub fn with_architectural_layer(mut self, layer: impl Into<String>) -> Self {
        self.architectural_layer = layer.into();
        self
    }
    pub fn with_spec_file(mut self, spec_file: impl Into<String>) -> Self {
        self.spec_file = spec_file.into();
        self
    }
    pub fn with_traceability(mut self, rn: impl Into<String>, rf: impl Into<String>) -> Self {
        self.business_rule_id = rn.into();
        self.functional_req_id = rf.into();
        self
    }
    pub fn with_glossary(mut self, glossary: DomainGlossary) -> Self {
        self.glossary = glossary;
        self
    }
    pub fn with_ast_slices(mut self, ast_slices: Vec<TaskAstFileSlice>) -> Self {
        self.ast_slices = ast_slices;
        self
    }
    pub fn with_living_memory_notes(mut self, notes: Vec<TaskLivingMemoryNote>) -> Self {
        self.living_memory_notes = notes;
        self
    }
    pub fn with_gherkin_scenarios(mut self, scenarios: Vec<GherkinScenario>) -> Self {
        self.gherkin_scenarios = scenarios;
        self
    }
    pub fn with_red_failure_evidence(mut self, evidence: impl Into<String>) -> Self {
        self.red_failure_evidence = evidence.into();
        self
    }
    pub fn with_token_budget(mut self, token_budget: usize) -> Self {
        self.token_budget = token_budget;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskContextBrief {
    pub cycle_id: String,
    pub task_id: String,
    pub section_1_contract_and_glossary: String,
    pub section_2_ast_and_living_memory: String,
    pub section_3_gherkin_red_and_invariants: String,
    pub compiled_markdown: String,
    pub estimated_tokens: usize,
    pub token_budget: usize,
    pub truncated: bool,
}

impl TaskContextBrief {
    pub fn as_prompt(&self) -> &str {
        &self.compiled_markdown
    }
    pub fn to_markdown(&self) -> &str {
        &self.compiled_markdown
    }
    pub fn to_json(&self) -> String {
        format!(
            "{{\"cycle_id\":\"{}\",\"task_id\":\"{}\",\"section_1_contract_and_glossary\":\"{}\",\"section_2_ast_and_living_memory\":\"{}\",\"section_3_gherkin_red_and_invariants\":\"{}\",\"compiled_markdown\":\"{}\",\"estimated_tokens\":{},\"token_budget\":{},\"truncated\":{}}}",
            escape_json(&self.cycle_id),
            escape_json(&self.task_id),
            escape_json(&self.section_1_contract_and_glossary),
            escape_json(&self.section_2_ast_and_living_memory),
            escape_json(&self.section_3_gherkin_red_and_invariants),
            escape_json(&self.compiled_markdown),
            self.estimated_tokens,
            self.token_budget,
            self.truncated
        )
    }
}

pub struct TaskBriefCompiler;

impl TaskBriefCompiler {
    pub fn estimate_tokens(content: &str) -> usize {
        content.len().div_ceil(4)
    }

    pub fn compile(input: &TaskBriefInput) -> Result<TaskContextBrief, DomainViolation> {
        if input.cycle_id.trim().is_empty() || input.task_id.trim().is_empty() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_brief_compiler".to_string(),
                details: "TaskBriefInput cycle_id and task_id cannot be empty".to_string(),
            });
        }
        let budget = if input.token_budget == 0 {
            DEFAULT_TASK_BRIEF_TOKEN_BUDGET
        } else {
            input.token_budget
        };
        let max_chars = budget.saturating_mul(4);
        let s1 = Self::render_section_1(input);
        let (s3, s3_trunc) = Self::render_section_3(input, max_chars / 3);
        let header = format!(
            "# Dossie de Contexto Pre-Fatiado: {} ({})\n\n",
            input.task_id, input.cycle_id
        );
        let s2_budget = max_chars
            .saturating_sub(header.len() + s1.len() + s3.len() + 4)
            .max(160);
        let (s2, s2_trunc) = Self::render_section_2(input, s2_budget);
        let mut truncated = s2_trunc || s3_trunc;
        let mut compiled = format!("{header}{s1}\n\n{s2}\n\n{s3}");

        if contains_prohibited_emoji(&compiled) || contains_ai_trailer(&compiled) {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RN-001".to_string(),
                intercepted_command: "TaskBriefCompiler::compile".to_string(),
                reason: "Task brief contains prohibited emoji or AI attribution trailer"
                    .to_string(),
                remediation: "Remove all emojis and AI trailers from task brief inputs".to_string(),
            });
        }
        if Self::estimate_tokens(&compiled) > budget {
            compiled = Self::clamp_to_char_budget(&compiled, max_chars);
            truncated = true;
        }
        Ok(TaskContextBrief {
            cycle_id: input.cycle_id.clone(),
            task_id: input.task_id.clone(),
            section_1_contract_and_glossary: s1,
            section_2_ast_and_living_memory: s2,
            section_3_gherkin_red_and_invariants: s3,
            estimated_tokens: Self::estimate_tokens(&compiled),
            compiled_markdown: compiled,
            token_budget: budget,
            truncated,
        })
    }

    fn render_section_1(input: &TaskBriefInput) -> String {
        let expected = if input.expected_files.is_empty() {
            "derive from specification".to_string()
        } else {
            input.expected_files.join(", ")
        };
        let g = SpecPromptBuilder::format_glossary_guidance(&input.glossary);
        let glossary_text = if g.is_empty() {
            "Glossario Ubiquo: nenhum termo restritivo adicional registrado."
        } else {
            g.trim_end()
        };
        format!(
            "## Secao 1: Contrato e Glossario\n- Ciclo: {}\n- Tarefa: {} ({})\n- Camada Arquitetural: {}\n- Especificacao Selada: {}\n- Rastreabilidade: {} / {}\n- Arquivo de Teste Alvo (RED -> GREEN): {}\n- Arquivos Esperados (expected_files): {}\n\n{}",
            input.cycle_id,
            input.task_id,
            input.task_title,
            input.architectural_layer,
            input.spec_file,
            input.business_rule_id,
            input.functional_req_id,
            input.target_test_file,
            expected,
            glossary_text
        )
    }

    fn render_section_2(input: &TaskBriefInput, char_budget: usize) -> (String, bool) {
        let mut out = String::from("## Secao 2: Contexto AST e Memoria Viva\n");
        let mut truncated = false;
        if input.ast_slices.is_empty() {
            out.push_str("- Fatias AST: nenhuma fatia pre-existente para os arquivos alvo.\n");
        } else {
            for s in &input.ast_slices {
                let callers = if s.callers.is_empty() {
                    "nenhum".to_string()
                } else {
                    s.callers.join(", ")
                };
                let callees = if s.callees.is_empty() {
                    "nenhum".to_string()
                } else {
                    s.callees.join(", ")
                };
                let entry = format!(
                    "### Arquivo AST: {}\n- Callers: {}\n- Callees: {}\n```rust\n{}\n```\n",
                    s.file_path,
                    callers,
                    callees,
                    s.sliced_content.trim()
                );
                if out.len() + entry.len() > char_budget {
                    let rem = char_budget.saturating_sub(out.len() + 48);
                    if rem > 0 {
                        out.push_str(&Self::clamp_to_char_budget(&entry, rem));
                        out.push('\n');
                    }
                    out.push_str("// [Context truncated to stay within budget]\n");
                    truncated = true;
                    break;
                }
                out.push_str(&entry);
            }
        }
        if !truncated && !input.living_memory_notes.is_empty() {
            out.push_str("### Memoria Viva (.trustkit/wiki/)\n");
            for n in &input.living_memory_notes {
                let line = format!("- [[{}]] ({}): {}\n", n.slug, n.title, n.snippet);
                if out.len() + line.len() > char_budget {
                    out.push_str("// [Context truncated to stay within budget]\n");
                    truncated = true;
                    break;
                }
                out.push_str(&line);
            }
        }
        (out.trim_end().to_string(), truncated)
    }

    fn render_section_3(input: &TaskBriefInput, red_char_cap: usize) -> (String, bool) {
        let mut out = String::from("## Secao 3: Cenarios Gherkin, Evidencia RED e Invariantes\n");
        if input.gherkin_scenarios.is_empty() {
            out.push_str(&format!(
                "### Cenario de Verificacao\n- Dado o contrato da tarefa {}\n- Quando a implementacao for concluida\n- Entao os testes em {} passam na fase GREEN.\n",
                input.task_id, input.target_test_file
            ));
        } else {
            for sc in &input.gherkin_scenarios {
                out.push_str(&format!("### Cenario: {}\n", sc.name));
                sc.given
                    .iter()
                    .for_each(|g| out.push_str(&format!("- Dado {g}\n")));
                sc.when
                    .iter()
                    .for_each(|w| out.push_str(&format!("- Quando {w}\n")));
                sc.then
                    .iter()
                    .for_each(|t| out.push_str(&format!("- Entao {t}\n")));
            }
        }
        let mut truncated = false;
        let red_raw = if input.red_failure_evidence.trim().is_empty() {
            "Falha RED verificada: substituir panic/stub inicial por assercoes reais do dominio."
        } else {
            input.red_failure_evidence.trim()
        };
        let cap = red_char_cap.max(120);
        let red_text = if red_raw.len() > cap {
            truncated = true;
            format!(
                "{}\n// [RED output truncated to budget]",
                Self::clamp_to_char_budget(red_raw, cap)
            )
        } else {
            red_raw.to_string()
        };
        out.push_str(&format!(
            "### Evidencia da Fase RED\n```text\n{red_text}\n```\n### Invariantes Constitucionais da Camada 0\n1. Zero Emojis e Zero AI Trailers em codigo, testes, documentacao e commits.\n2. Proibicao absoluta de stubs triviais (ex: assert!(true)) e de valores null.\n3. Executar a suite de testes e garantir transicao deterministica RED -> GREEN."
        ));
        (out, truncated)
    }

    fn clamp_to_char_budget(text: &str, max_chars: usize) -> String {
        if text.len() <= max_chars {
            return text.to_string();
        }
        let mut end = max_chars;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text[..end].to_string()
    }
}

fn escape_json(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
