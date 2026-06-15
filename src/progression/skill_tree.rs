pub struct SkillNode {
    pub id: &'static str,
    pub label: &'static str,
    pub deps: &'static [&'static str],
    pub description: &'static str,
}

impl SkillNode {
    pub fn is_unlocked(&self, unlocked: &[String]) -> bool {
        unlocked.iter().any(|u| u == self.id)
    }

    pub fn is_available(&self, unlocked: &[String]) -> bool {
        self.deps.iter().all(|dep| unlocked.iter().any(|u| u == dep))
    }
}

pub static SKILL_NODES: &[SkillNode] = &[
    SkillNode { id: "hjkl",         label: "h j k l",         deps: &[],                         description: "Basic movement — left, down, up, right" },
    SkillNode { id: "insert",       label: "i a o",            deps: &["hjkl"],                   description: "Enter insert mode before, after, on new line" },
    SkillNode { id: "escape",       label: "Esc",              deps: &["insert"],                 description: "Return to Normal mode" },
    SkillNode { id: "undo",         label: "u  Ctrl-r",        deps: &["insert"],                 description: "Undo and redo changes" },
    SkillNode { id: "dd_yy_p",      label: "dd  yy  p",        deps: &["hjkl"],                   description: "Delete line, yank line, paste" },
    SkillNode { id: "x",            label: "x",                deps: &["hjkl"],                   description: "Delete character under cursor" },
    SkillNode { id: "wq",           label: ":wq  :q!",         deps: &["escape"],                 description: "Write-quit and force-quit commands" },
    SkillNode { id: "w_b_e",        label: "w  b  e",          deps: &["hjkl"],                   description: "Word-wise movement forward, backward, end" },
    SkillNode { id: "zero_dollar",  label: "0  $",             deps: &["hjkl"],                   description: "Jump to start / end of line" },
    SkillNode { id: "gg_G",         label: "gg  G",            deps: &["zero_dollar"],            description: "Jump to first / last line" },
    SkillNode { id: "I_A_O",        label: "I  A  O",          deps: &["insert"],                 description: "Insert at line start / end / new line above" },
    SkillNode { id: "ciw",          label: "ciw",              deps: &["I_A_O", "w_b_e"],         description: "Change inner word" },
    SkillNode { id: "fFtT",         label: "f  F  t  T",       deps: &["w_b_e"],                  description: "Find character forward / backward" },
    SkillNode { id: "semicolon",    label: ";  ,",             deps: &["fFtT"],                   description: "Repeat / reverse last find" },
    SkillNode { id: "text_objects", label: "ci\"  ca{  di(",   deps: &["ciw"],                    description: "Text objects — inner/around quotes, braces, parens" },
    SkillNode { id: "dot_repeat",   label: ". repeat",         deps: &["undo"],                   description: "Repeat last change" },
    SkillNode { id: "named_regs",   label: "\"a  \"b",         deps: &["dd_yy_p"],                description: "Named registers for yank and paste" },
    SkillNode { id: "visual",       label: "v  V",             deps: &["hjkl"],                   description: "Visual and Visual-Line selection mode" },
    SkillNode { id: "substitute",   label: ":s/find/replace/", deps: &["wq"],                     description: "Substitute text in the current line" },
    SkillNode { id: "global_sub",   label: ":%s//g",           deps: &["substitute"],             description: "Global substitution across all lines" },
    SkillNode { id: "count_prefix", label: "3w  5dd  2yy",     deps: &["w_b_e", "dd_yy_p"],      description: "Count prefix for motion repetition" },
    SkillNode { id: "macros",       label: "qq  @q  @@",       deps: &["named_regs"],             description: "Record and replay macros" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_nodes_not_empty() {
        assert!(!SKILL_NODES.is_empty());
    }

    #[test]
    fn hjkl_node_has_no_deps() {
        let node = SKILL_NODES.iter().find(|n| n.id == "hjkl").unwrap();
        assert!(node.deps.is_empty());
    }

    #[test]
    fn w_b_e_depends_on_hjkl() {
        let node = SKILL_NODES.iter().find(|n| n.id == "w_b_e").unwrap();
        assert!(node.deps.contains(&"hjkl"));
    }

    #[test]
    fn all_dep_ids_exist() {
        let ids: Vec<&str> = SKILL_NODES.iter().map(|n| n.id).collect();
        for node in SKILL_NODES.iter() {
            for dep in node.deps.iter() {
                assert!(ids.contains(dep), "dep '{}' not found for node '{}'", dep, node.id);
            }
        }
    }

    #[test]
    fn is_unlocked_when_in_set() {
        let unlocked = vec!["hjkl".to_string(), "w_b_e".to_string()];
        let node = SKILL_NODES.iter().find(|n| n.id == "hjkl").unwrap();
        assert!(node.is_unlocked(&unlocked));
    }

    #[test]
    fn is_available_when_all_deps_unlocked() {
        let unlocked = vec!["hjkl".to_string()];
        let node = SKILL_NODES.iter().find(|n| n.id == "w_b_e").unwrap();
        assert!(node.is_available(&unlocked));
    }
}
