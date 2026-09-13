//! Centralized user-interface translations.
//!
//! Keep human-facing strings here instead of scattering literals throughout
//! the platform front ends. Calculator operator/function labels are deliberately
//! kept language-neutral where Windows Calculator traditionally used compact
//! mathematical abbreviations.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Portuguese,
    Spanish,
    Greek,
}

impl Default for Language {
    fn default() -> Self {
        Self::English
    }
}

impl Language {
    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Portuguese => "pt",
            Self::Spanish => "es",
            Self::Greek => "el",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "en" | "eng" | "english" | "en-us" | "en_us" => Some(Self::English),
            "pt" | "por" | "portuguese" | "português" | "pt-br" | "pt_br" => {
                Some(Self::Portuguese)
            }
            "es" | "spa" | "spanish" | "español" | "es-es" | "es_es" => {
                Some(Self::Spanish)
            }
            "el" | "ell" | "greek" | "ελληνικά" | "el-gr" | "el_gr" => Some(Self::Greek),
            _ => None,
        }
    }

    /// Language names are intentionally autonyms so the Language submenu stays
    /// understandable even after switching to an unfamiliar language.
    pub const fn autonym(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Portuguese => "Português (Brasil)",
            Self::Spanish => "Español",
            Self::Greek => "Ελληνικά",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Strings {
    language: Language,
}

impl Strings {
    pub const fn new(language: Language) -> Self {
        Self { language }
    }

    /// Compact financial labels; explanations remain in What's This?.
    pub fn hp_key_label(self, key: crate::hp12c::Key, shift: u8, separator: char) -> &'static str {
        use crate::hp12c::Key;
        use Language::*;
        if key == Key::Back { return self.runtime_message("Back").unwrap_or("Back"); }
        if shift == 1 {
            if let Some(digit) = key.digit() {
                return ["FIX 0", "FIX 1", "FIX 2", "FIX 3", "FIX 4", "FIX 5", "FIX 6", "FIX 7", "FIX 8", "FIX 9"][digit as usize];
            }
            if key == Key::Dot { return "SCI"; }
        }
        if shift == 2 {
            match key {
                Key::D1 => return if self.language == Greek { "Εκτ. x" } else { "Est. x" },
                Key::D2 => return if self.language == Greek { "Εκτ. y" } else { "Est. y" },
                Key::D0 => return match self.language { English => "Mean", Portuguese => "Média", Spanish => "Media", Greek => "Μέσος" },
                Key::D6 => return match self.language { English => "W.avg", Portuguese | Spanish => "M.pond", Greek => "Στ. μ." },
                _ => {}
            }
        }
        let (main, f, g) = key.labels();
        match shift {
            1 if !f.is_empty() => f,
            2 if !g.is_empty() => g,
            _ if key == Key::Dot && separator == ',' => ",",
            _ => main,
        }
    }

    pub const fn calculator_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Αριθμομηχανή",
            Language::English => "Calculator",
            Language::Portuguese => "Calculadora",
            Language::Spanish => "Calculadora",
        }
    }

    pub const fn edit_menu(self) -> &'static str {
        match self.language {
            Language::Greek => "&Επεξεργασία",
            Language::English => "&Edit",
            Language::Portuguese => "&Editar",
            Language::Spanish => "&Editar",
        }
    }


    pub const fn undo(self) -> &'static str {
        match self.language {
            Language::Greek => "&Αναίρεση\tCtrl+Z",
            Language::English => "&Undo\tCtrl+Z",
            Language::Portuguese => "&Desfazer\tCtrl+Z",
            Language::Spanish => "&Deshacer\tCtrl+Z",
        }
    }

    pub const fn redo(self) -> &'static str {
        match self.language {
            Language::Greek => "Ε&πανάληψη\tCtrl+Y",
            Language::English => "&Redo\tCtrl+Y",
            Language::Portuguese => "&Refazer\tCtrl+Y",
            Language::Spanish => "&Rehacer\tCtrl+Y",
        }
    }

    pub const fn copy(self) -> &'static str {
        match self.language {
            Language::Greek => "Α&ντιγραφή\tCtrl+C",
            Language::English => "&Copy\tCtrl+C",
            Language::Portuguese => "&Copiar\tCtrl+C",
            Language::Spanish => "&Copiar\tCtrl+C",
        }
    }

    pub const fn paste(self) -> &'static str {
        match self.language {
            Language::Greek => "Επι&κόλληση\tCtrl+V",
            Language::English => "&Paste\tCtrl+V",
            Language::Portuguese => "C&olar\tCtrl+V",
            Language::Spanish => "&Pegar\tCtrl+V",
        }
    }

    pub const fn view_menu(self) -> &'static str {
        match self.language {
            Language::Greek => "&Προβολή",
            Language::English => "&View",
            Language::Portuguese => "E&xibir",
            Language::Spanish => "&Ver",
        }
    }

    pub const fn scientific(self) -> &'static str {
        match self.language {
            Language::Greek => "&Επιστημονική",
            Language::English => "&Scientific",
            Language::Portuguese => "&Científica",
            Language::Spanish => "&Científica",
        }
    }

    pub const fn standard(self) -> &'static str {
        match self.language {
            Language::Greek => "&Βασική",
            Language::English => "S&tandard",
            Language::Portuguese => "&Padrão",
            Language::Spanish => "&Estándar",
        }
    }

    pub const fn history(self) -> &'static str {
        match self.language {
            Language::Greek => "&Ιστορικό",
            Language::English => "&History",
            Language::Portuguese => "&Histórico",
            Language::Spanish => "&Historial",
        }
    }

    pub const fn history_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Ιστορικό",
            Language::English => "History",
            Language::Portuguese => "Histórico",
            Language::Spanish => "Historial",
        }
    }

    pub const fn clear_history(self) -> &'static str {
        match self.language {
            Language::Greek => "Εκκαθάριση",
            Language::English => "Clear",
            Language::Portuguese => "Limpar",
            Language::Spanish => "Borrar",
        }
    }

    pub const fn language_menu(self) -> &'static str {
        match self.language {
            Language::Greek => "&Γλώσσα",
            Language::English => "&Language",
            Language::Portuguese => "&Idioma",
            Language::Spanish => "&Idioma",
        }
    }

    pub const fn decimal_separator_menu(self) -> &'static str {
        match self.language {
            Language::Greek => "&Δεκαδικό σύμβολο",
            Language::English => "&Decimal separator",
            Language::Portuguese => "&Separador decimal",
            Language::Spanish => "&Separador decimal",
        }
    }

    pub const fn period_separator(self) -> &'static str {
        match self.language {
            Language::Greek => "&Τελεία (.)",
            Language::English => "&Period (.)",
            Language::Portuguese => "&Ponto (.)",
            Language::Spanish => "&Punto (.)",
        }
    }

    pub const fn comma_separator(self) -> &'static str {
        match self.language {
            Language::Greek => "&Κόμμα (,)",
            Language::English => "&Comma (,)",
            Language::Portuguese => "&Vírgula (,)",
            Language::Spanish => "&Coma (,)",
        }
    }

    pub const fn graph(self) -> &'static str {
        match self.language {
            Language::Greek => "&Γράφημα",
            Language::English => "&Graph",
            Language::Portuguese => "&Gráfico",
            Language::Spanish => "&Gráfico",
        }
    }

    pub const fn graph_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Εμφάνιση ή απόκρυψη του γραφήματος.",
            Language::English => "Show or hide the graph panel.",
            Language::Portuguese => "Mostrar ou ocultar o painel de gráfico.",
            Language::Spanish => "Mostrar u ocultar el panel de gráfico.",
        }
    }

    pub const fn graph_function(self) -> &'static str {
        match self.language {
            Language::Greek => "Συνάρτηση:",
            Language::English => "Function:",
            Language::Portuguese => "Função:",
            Language::Spanish => "Función:",
        }
    }

    pub const fn graph_plot(self) -> &'static str {
        match self.language {
            Language::Greek => "Σχεδίαση",
            Language::English => "Plot",
            Language::Portuguese => "Traçar",
            Language::Spanish => "Trazar",
        }
    }

    pub const fn graph_clear(self) -> &'static str {
        match self.language {
            Language::Greek => "Καθαρισμός",
            Language::English => "Clear graph",
            Language::Portuguese => "Limpar gráfico",
            Language::Spanish => "Borrar gráfico",
        }
    }

    pub const fn graph_export(self) -> &'static str {
        match self.language {
            Language::Greek => "Εξαγωγή",
            Language::English => "Export",
            Language::Portuguese => "Exportar",
            Language::Spanish => "Exportar",
        }
    }

    pub const fn graph_roots_not_plotted(self) -> &'static str {
        match self.language {
            Language::Greek => "Ρίζες: σχεδιάστε πρώτα μια συνάρτηση.",
            Language::English => "Roots: plot a function first.",
            Language::Portuguese => "Raízes: trace uma função primeiro.",
            Language::Spanish => "Raíces: trace una función primero.",
        }
    }

    pub const fn graph_roots_visible(self) -> &'static str {
        match self.language {
            Language::Greek => "Ρίζες στο ορατό εύρος: x = ",
            Language::English => "Roots in visible range: x = ",
            Language::Portuguese => "Raízes no intervalo visível: x = ",
            Language::Spanish => "Raíces en el intervalo visible: x = ",
        }
    }

    pub const fn graph_no_roots(self) -> &'static str {
        match self.language {
            Language::Greek => "Δεν υπάρχουν ρίζες στο ορατό εύρος.",
            Language::English => "No roots in visible range.",
            Language::Portuguese => "Nenhuma raiz no intervalo visível.",
            Language::Spanish => "No hay raíces en el intervalo visible.",
        }
    }

    pub const fn graph_infinite_roots(self) -> &'static str {
        match self.language {
            Language::Greek => "Άπειρες ρίζες στο ορατό εύρος.",
            Language::English => "Infinitely many roots in the visible range.",
            Language::Portuguese => "Há infinitas raízes no intervalo visível.",
            Language::Spanish => "Hay infinitas raíces en el intervalo visible.",
        }
    }

    pub const fn graph_roots_unreliable(self) -> &'static str {
        match self.language {
            Language::Greek => "Δεν είναι δυνατός ο αξιόπιστος προσδιορισμός ριζών.",
            Language::English => "Unable to determine roots reliably.",
            Language::Portuguese => "Não foi possível determinar as raízes com segurança.",
            Language::Spanish => "No fue posible determinar las raíces de forma fiable.",
        }
    }

    pub const fn options_menu(self) -> &'static str {
        match self.language {
            Language::Greek => "&Ρυθμίσεις...", Language::English => "&Settings...", Language::Portuguese => "&Configurações...", Language::Spanish => "&Ajustes..." }
    }
    pub const fn shortcuts_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Συντομεύσεις πληκτρολογίου", Language::English => "Keyboard Shortcuts", Language::Portuguese => "Atalhos de teclado", Language::Spanish => "Atajos de teclado" }
    }
    pub const fn press_key_for(self) -> &'static str {
        match self.language {
            Language::Greek => "Πατήστε πλήκτρο για", Language::English => "Press key for", Language::Portuguese => "Pressione uma tecla para", Language::Spanish => "Pulse una tecla para" }
    }
    pub const fn shortcut_listening(self) -> &'static str {
        match self.language {
            Language::Greek => "Πατήστε πλήκτρο ή συνδυασμό Ctrl/Shift...", Language::English => "Press a key or Ctrl/Shift combination now...", Language::Portuguese => "Pressione uma tecla ou combinação com Ctrl/Shift...", Language::Spanish => "Pulse una tecla o combinación con Ctrl/Mayús..." }
    }
    pub const fn shortcut_recorded(self) -> &'static str {
        match self.language {
            Language::Greek => "Η συντόμευση καταγράφηκε. Αποθηκεύστε για εφαρμογή.", Language::English => "Shortcut recorded. Save to apply.", Language::Portuguese => "Atalho registrado. Salve para aplicar.", Language::Spanish => "Atajo registrado. Guarde para aplicar." }
    }
    pub const fn shortcut_action(self) -> &'static str {
        match self.language {
            Language::Greek => "Ενέργεια", Language::English => "Action", Language::Portuguese => "Ação", Language::Spanish => "Acción" }
    }
    pub const fn shortcut_search(self) -> &'static str {
        match self.language {
            Language::Greek => "Αναζήτηση συντομεύσεων", Language::English => "Search shortcuts", Language::Portuguese => "Pesquisar atalhos", Language::Spanish => "Buscar atajos" }
    }
    pub const fn shortcut_assignment_section(self) -> &'static str {
        match self.language {
            Language::Greek => "Αντιστοίχιση συντομεύσεων", Language::English => "Shortcut assignment", Language::Portuguese => "Atribuição de atalhos", Language::Spanish => "Asignación de atajos" }
    }
    pub const fn shortcut_presets_section(self) -> &'static str {
        match self.language {
            Language::Greek => "Προεπιλογές συντομεύσεων", Language::English => "Shortcut presets", Language::Portuguese => "Predefinições de atalhos", Language::Spanish => "Preajustes de atajos" }
    }
    pub const fn shortcut_preset(self) -> &'static str {
        match self.language {
            Language::Greek => "Προεπιλογή", Language::English => "Preset", Language::Portuguese => "Predefinição", Language::Spanish => "Preajuste" }
    }
    pub const fn shortcut_available_presets(self) -> &'static str {
        match self.language {
            Language::Greek => "Διαθέσιμες προεπιλογές", Language::English => "Available presets", Language::Portuguese => "Predefinições disponíveis", Language::Spanish => "Preajustes disponibles" }
    }
    pub const fn shortcut_load_preset(self) -> &'static str {
        match self.language {
            Language::Greek => "Φόρτωση προεπιλογής", Language::English => "Load Preset", Language::Portuguese => "Carregar predefinição", Language::Spanish => "Cargar preajuste" }
    }
    pub const fn shortcut_save_preset(self) -> &'static str {
        match self.language {
            Language::Greek => "Αποθήκευση προεπιλογής", Language::English => "Save Preset", Language::Portuguese => "Salvar predefinição", Language::Spanish => "Guardar preajuste" }
    }
    pub const fn shortcut_delete_preset(self) -> &'static str {
        match self.language {
            Language::Greek => "Διαγραφή προεπιλογής", Language::English => "Delete Preset", Language::Portuguese => "Excluir predefinição", Language::Spanish => "Eliminar preajuste" }
    }
    pub fn shortcut_delete_confirmation(self, name: &str) -> String {
        match self.language {
            Language::Greek => format!("Διαγραφή της προεπιλογής \"{name}\";\n\nΔεν είναι δυνατή η αναίρεση."),
            Language::English => format!("Delete shortcut preset \"{name}\"?\n\nThis cannot be undone."),
            Language::Portuguese => format!("Excluir a predefinição de atalhos \"{name}\"?\n\nEsta ação não pode ser desfeita."),
            Language::Spanish => format!("¿Eliminar el preajuste de atajos \"{name}\"?\n\nEsta acción no se puede deshacer."),
        }
    }
    pub const fn shortcut_refresh_presets(self) -> &'static str {
        match self.language {
            Language::Greek => "Ανανέωση", Language::English => "Refresh", Language::Portuguese => "Atualizar", Language::Spanish => "Actualizar" }
    }
    pub const fn shortcut_keys(self) -> &'static str {
        match self.language {
            Language::Greek => "Συντομεύσεις (χωρίστε τις επιλογές με κόμματα)", Language::English => "Shortcuts (separate alternatives with commas)", Language::Portuguese => "Atalhos (separe alternativas com vírgulas)", Language::Spanish => "Atajos (separe alternativas con comas)" }
    }
    pub const fn shortcut_default(self) -> &'static str {
        match self.language {
            Language::Greek => "Προεπιλεγμένη", Language::English => "Default", Language::Portuguese => "Padrão", Language::Spanish => "Predeterminado" }
    }
    pub const fn restore_defaults(self) -> &'static str {
        match self.language {
            Language::Greek => "Επαναφορά προεπιλογών", Language::English => "Restore Defaults", Language::Portuguese => "Restaurar padrões", Language::Spanish => "Restaurar valores" }
    }
    pub const fn shortcut_instructions(self) -> &'static str {
        match self.language {
            Language::Greek => "Παραδείγματα: C, Escape ή Ctrl+Shift+K. Χρησιμοποιήστε Plus και Comma για + και κόμμα.\nΚενό πεδίο: απενεργοποίηση. C: εκκαθάριση. Shift+C: δεκαεξαδικό C.\nΗ επιλογή κειμένου και η επεξεργασία γραφήματος διατηρούν τις συντομεύσεις τους.",
            Language::English => "Examples: C, Escape or Ctrl+Shift+K. Use Plus and Comma for punctuation.\nLeave blank to disable. Defaults: C clears; Shift+C enters hex C.\nText selection and graph editing keep their native shortcuts.",
            Language::Portuguese => "Exemplos: C, Escape ou Ctrl+Shift+K. Use Plus e Comma para + e vírgula.\nVazio desativa. C limpa; Shift+C insere C hexadecimal.\nSeleção de texto e edição do gráfico mantêm seus atalhos nativos.",
            Language::Spanish => "Ejemplos: C, Escape o Ctrl+Shift+K. Use Plus y Comma para + y coma.\nVacío desactiva. C borra; Shift+C introduce C hexadecimal.\nLa selección de texto y el gráfico conservan sus atajos nativos.",
        }
    }
    pub const fn shortcut_preset_instructions(self) -> &'static str {
        match self.language {
            Language::Greek => "Επιλέξτε προεπιλογή ή εισαγάγετε νέο όνομα. Οι προεπιλογές είναι αρχεία shortcuts/*.cfg.\nΗ επαναφορά χρησιμοποιεί πάντα τις αρχικές ενσωματωμένες συντομεύσεις.",
            Language::English => "Choose an existing preset or type a new name. Presets are plain-text shortcuts/*.cfg files.\nRestore Defaults always uses OpenCalc's pristine built-in shortcut table.",
            Language::Portuguese => "Escolha uma predefinição existente ou digite um novo nome. As predefinições são arquivos de texto shortcuts/*.cfg.\nRestaurar padrões sempre usa a tabela interna intacta do OpenCalc.",
            Language::Spanish => "Elija un preajuste existente o escriba un nombre nuevo. Los preajustes son archivos de texto shortcuts/*.cfg.\nRestaurar valores siempre usa la tabla interna intacta de OpenCalc.",
        }
    }

    pub const fn graph_export_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Εξαγωγή γραφήματος",
            Language::English => "Export graph",
            Language::Portuguese => "Exportar gráfico",
            Language::Spanish => "Exportar gráfico",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub const fn graph_export_filter(self) -> &'static str {
        match self.language {
            Language::Greek => "Εικόνες γραφήματος (*.png, *.jpg, *.jpeg, *.svg)",
            Language::English => "Graph images (*.png, *.jpg, *.jpeg, *.svg)",
            Language::Portuguese => "Imagens de gráfico (*.png, *.jpg, *.jpeg, *.svg)",
            Language::Spanish => "Imágenes de gráfico (*.png, *.jpg, *.jpeg, *.svg)",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub const fn graph_export_local_file_required(self) -> &'static str {
        match self.language {
            Language::Greek => "Επιλέξτε τοπικό αρχείο προορισμού.",
            Language::English => "Select a local file destination.",
            Language::Portuguese => "Selecione um destino de arquivo local.",
            Language::Spanish => "Seleccione un destino de archivo local.",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub const fn graph_export_window_identifier_error(self) -> &'static str {
        match self.language {
            Language::Greek => "Δεν ήταν δυνατή η αναγνώριση του παραθύρου.",
            Language::English => "The application window could not be identified.",
            Language::Portuguese => "Não foi possível identificar a janela do aplicativo.",
            Language::Spanish => "No se pudo identificar la ventana de la aplicación.",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub const fn graph_export_no_destination(self) -> &'static str {
        match self.language {
            Language::Greek => "Δεν επιλέχθηκε αρχείο προορισμού.",
            Language::English => "The file chooser returned no destination.",
            Language::Portuguese => "O seletor de arquivos não retornou um destino.",
            Language::Spanish => "El selector de archivos no devolvió un destino.",
        }
    }

    pub const fn save(self) -> &'static str {
        match self.language {
            Language::Greek => "Αποθήκευση",
            Language::English => "Save",
            Language::Portuguese => "Salvar",
            Language::Spanish => "Guardar",
        }
    }

    pub const fn cancel(self) -> &'static str {
        match self.language {
            Language::Greek => "Ακύρωση",
            Language::English => "Cancel",
            Language::Portuguese => "Cancelar",
            Language::Spanish => "Cancelar",
        }
    }

    pub const fn graph_export_error(self) -> &'static str {
        match self.language {
            Language::Greek => "Αδυναμία εξαγωγής γραφήματος",
            Language::English => "Could not export graph",
            Language::Portuguese => "Não foi possível exportar o gráfico",
            Language::Spanish => "No se pudo exportar el gráfico",
        }
    }

    pub const fn graph_plot_error(self) -> &'static str {
        match self.language {
            Language::Greek => "Αδυναμία σχεδίασης συνάρτησης",
            Language::English => "Could not plot function",
            Language::Portuguese => "Não foi possível traçar a função",
            Language::Spanish => "No se pudo trazar la función",
        }
    }

    pub const fn help_menu(self) -> &'static str {
        match self.language {
            Language::Greek => "&Βοήθεια",
            Language::English => "&Help",
            Language::Portuguese => "&Ajuda",
            Language::Spanish => "A&yuda",
        }
    }

    pub const fn help_topics(self) -> &'static str {
        match self.language {
            Language::Greek => "&Θέματα βοήθειας\tF1",
            Language::English => "&Help Topics\tF1",
            Language::Portuguese => "&Tópicos da Ajuda\tF1",
            Language::Spanish => "&Temas de ayuda\tF1",
        }
    }

    pub const fn about_opencalc(self) -> &'static str {
        match self.language {
            Language::Greek => "&Σχετικά με το OpenCalc",
            Language::English => "&About OpenCalc",
            Language::Portuguese => "&Sobre o OpenCalc",
            Language::Spanish => "&Acerca de OpenCalc",
        }
    }

    pub const fn about_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Σχετικά με το OpenCalc",
            Language::English => "About OpenCalc",
            Language::Portuguese => "Sobre o OpenCalc",
            Language::Spanish => "Acerca de OpenCalc",
        }
    }

    pub const fn about_body(self) -> &'static str {
        match self.language {
            Language::Greek => "OpenCalc\n\nΕπανυλοποίηση της αριθμομηχανής των Windows 95 σε Rust\nΕγγενές περιβάλλον wxDragon στα Windows και GTK4 στο Linux. Διορθωμένος αναλυτής εκφράσεων.",
            Language::English => "OpenCalc\n\nWindows 95 Calculator reimplementation in Rust\nNative wxDragon interface on Windows; native GTK4 interface on Linux; corrected expression parser.",
            Language::Portuguese => "OpenCalc\n\nReimplementação da Calculadora do Windows 95 em Rust\nInterface nativa wxDragon no Windows; interface nativa GTK4 no Linux; analisador de expressões corrigido.",
            Language::Spanish => "OpenCalc\n\nReimplementación de la Calculadora de Windows 95 en Rust\nInterfaz nativa wxDragon en Windows; interfaz nativa GTK4 en Linux; analizador de expresiones corregido.",
        }
    }

    pub const fn help_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Βοήθεια αριθμομηχανής",
            Language::English => "Calculator Help",
            Language::Portuguese => "Ajuda da Calculadora",
            Language::Spanish => "Ayuda de la Calculadora",
        }
    }

    pub const fn statistics_box_title(self) -> &'static str {
        match self.language {
            Language::Greek => "Στατιστικά",
            Language::English => "Statistics Box",
            Language::Portuguese => "Caixa de Estatística",
            Language::Spanish => "Cuadro de estadísticas",
        }
    }

    pub const fn whats_this(self) -> &'static str {
        match self.language {
            Language::Greek => "Τι είναι αυτό;",
            Language::English => "What's This?",
            Language::Portuguese => "O que é isto?",
            Language::Spanish => "¿Qué es esto?",
        }
    }

    pub const fn settings_error_prefix(self) -> &'static str {
        match self.language {
            Language::Greek => "Αδυναμία αποθήκευσης των ρυθμίσεων",
            Language::English => "Could not save calculator settings",
            Language::Portuguese => "Não foi possível salvar as configurações da calculadora",
            Language::Spanish => "No se pudo guardar la configuración de la calculadora",
        }
    }

    /// Translate model/parser/platform messages without coupling those layers to
    /// the UI language.  They keep stable English diagnostic strings internally;
    /// the presentation layer maps them here.
    pub fn runtime_message(self, message: &str) -> Option<&'static str> {
        if let Some(text) = self.extra_message(message) { return Some(text); }
        match self.language {
            Language::Greek => match message {
                "Cannot divide by zero." => Some("Δεν επιτρέπεται η διαίρεση με το μηδέν."),
                "Invalid input for function." => Some("Μη έγκυρη είσοδος συνάρτησης."),
                "Result of function is undefined." => Some("Το αποτέλεσμα της συνάρτησης δεν ορίζεται."),
                "Result is too large." => Some("Το αποτέλεσμα είναι πολύ μεγάλο."),
                "Result is too small." => Some("Το αποτέλεσμα είναι πολύ μικρό."),
                "Missing digits after numeric base prefix." => Some("Λείπουν ψηφία μετά το πρόθεμα αριθμητικής βάσης."),
                "Invalid based integer" => Some("Μη έγκυρος ακέραιος στη συγκεκριμένη βάση"),
                "Missing identifier" => Some("Λείπει αναγνωριστικό"),
                "Invalid number." => Some("Μη έγκυρος αριθμός."),
                "Invalid number" => Some("Μη έγκυρος αριθμός"),
                "Missing closing parenthesis." => Some("Λείπει η δεξιά παρένθεση."),
                "Unknown operator." => Some("Άγνωστος τελεστής."),
                "Calculator is in error state." => Some("Η αριθμομηχανή βρίσκεται σε κατάσταση σφάλματος."),
                "Invalid integer" => Some("Μη έγκυρος ακέραιος"),
                "Cannot open Clipboard." => Some("Αδυναμία ανοίγματος του προχείρου."),
                "There is not enough memory for data.\rClose one or more programs, and then try again." => Some("Δεν υπάρχει αρκετή μνήμη για τα δεδομένα.\rΚλείστε προγράμματα και δοκιμάστε ξανά."),
                "Not Enough Memory" => Some("Ανεπαρκής μνήμη"),
                "The clipboard could not be opened." => Some("Αδυναμία ανοίγματος του προχείρου."),
                "The clipboard could not be cleared." => Some("Αδυναμία εκκαθάρισης του προχείρου."),
                "Not enough memory to copy the result." => Some("Ανεπαρκής μνήμη για αντιγραφή του αποτελέσματος."),
                "The clipboard memory could not be locked." => Some("Αδυναμία δέσμευσης της μνήμης του προχείρου."),
                "The result could not be copied to the clipboard." => Some("Αδυναμία αντιγραφής του αποτελέσματος στο πρόχειρο."),
                "The clipboard text could not be read." => Some("Αδυναμία ανάγνωσης κειμένου από το πρόχειρο."),
                "Clipboard integration is currently implemented for Windows only." => Some("Η ενσωμάτωση προχείρου υποστηρίζεται μόνο στα Windows."),
                "hlp-viewer.exe was not found. Place it beside the Calculator executable." => Some("Δεν βρέθηκε το hlp-viewer.exe. Τοποθετήστε το δίπλα στο εκτελέσιμο της αριθμομηχανής."),
                "hlp-viewer was not found. Place the native executable beside OpenCalc." => Some("Δεν βρέθηκε το hlp-viewer. Τοποθετήστε το δίπλα στο OpenCalc."),
                "CALC.HLP was not found. Place CALC.HLP beside Calculator (or in the current directory); the Windows HELP directory is also checked." => Some("Δεν βρέθηκε το CALC.HLP. Τοποθετήστε το δίπλα στην αριθμομηχανή ή στον τρέχοντα φάκελο."),
                "The Help file for the selected language was not found. Keep the localized HLP/CNT files in the Help directory beside OpenCalc." => Some("Δεν βρέθηκε αρχείο βοήθειας για την επιλεγμένη γλώσσα. Τοποθετήστε τα αρχεία HLP/CNT στον φάκελο Help δίπλα στο OpenCalc."),
                _ => None,
            },
            Language::English => match message {
                "Cannot divide by zero." => Some("Cannot divide by zero."),
                "Invalid input for function." => Some("Invalid input for function."),
                "Result of function is undefined." => Some("Result of function is undefined."),
                "Result is too large." => Some("Result is too large."),
                "Result is too small." => Some("Result is too small."),
                "Missing digits after numeric base prefix." => Some("Missing digits after numeric base prefix."),
                "Invalid based integer" => Some("Invalid based integer"),
                "Missing identifier" => Some("Missing identifier"),
                "Invalid number." => Some("Invalid number."),
                "Invalid number" => Some("Invalid number"),
                "Missing closing parenthesis." => Some("Missing closing parenthesis."),
                "Unknown operator." => Some("Unknown operator."),
                "Calculator is in error state." => Some("Calculator is in error state."),
                "Invalid integer" => Some("Invalid integer"),
                "Cannot open Clipboard." => Some("Cannot open Clipboard."),
                "There is not enough memory for data.\rClose one or more programs, and then try again." => Some("There is not enough memory for data.\rClose one or more programs, and then try again."),
                "Not Enough Memory" => Some("Not Enough Memory"),
                "The clipboard could not be opened." => Some("The clipboard could not be opened."),
                "The clipboard could not be cleared." => Some("The clipboard could not be cleared."),
                "Not enough memory to copy the result." => Some("Not enough memory to copy the result."),
                "The clipboard memory could not be locked." => Some("The clipboard memory could not be locked."),
                "The result could not be copied to the clipboard." => Some("The result could not be copied to the clipboard."),
                "The clipboard text could not be read." => Some("The clipboard text could not be read."),
                "Clipboard integration is currently implemented for Windows only." => Some("Clipboard integration is currently implemented for Windows only."),
                "hlp-viewer.exe was not found. Place it beside the Calculator executable." => Some("hlp-viewer.exe was not found. Place it beside the Calculator executable."),
                "hlp-viewer was not found. Place the native executable beside OpenCalc." => Some("hlp-viewer was not found. Place the native executable beside OpenCalc."),
                "CALC.HLP was not found. Place CALC.HLP beside Calculator (or in the current directory); the Windows HELP directory is also checked." => Some("CALC.HLP was not found. Place CALC.HLP beside Calculator (or in the current directory); the Windows HELP directory is also checked."),
                "The Help file for the selected language was not found. Keep the localized HLP/CNT files in the Help directory beside OpenCalc." => Some("The Help file for the selected language was not found. Keep the localized HLP/CNT files in the Help directory beside OpenCalc."),
                _ => None,
            },
            Language::Portuguese => match message {
                "Cannot divide by zero." => Some("Não é possível dividir por zero."),
                "Invalid input for function." => Some("Entrada inválida para a função."),
                "Result of function is undefined." => Some("O resultado da função é indefinido."),
                "Result is too large." => Some("O resultado é grande demais."),
                "Result is too small." => Some("O resultado é pequeno demais."),
                "Missing digits after numeric base prefix." => Some("Faltam dígitos após o prefixo da base numérica."),
                "Invalid based integer" => Some("Inteiro com base inválido"),
                "Missing identifier" => Some("Identificador ausente"),
                "Invalid number." => Some("Número inválido."),
                "Invalid number" => Some("Número inválido"),
                "Missing closing parenthesis." => Some("Falta o parêntese de fechamento."),
                "Unknown operator." => Some("Operador desconhecido."),
                "Calculator is in error state." => Some("A calculadora está em estado de erro."),
                "Invalid integer" => Some("Inteiro inválido"),
                "Cannot open Clipboard." => Some("Não foi possível abrir a Área de Transferência."),
                "There is not enough memory for data.\rClose one or more programs, and then try again." => Some("Não há memória suficiente para os dados.\rFeche um ou mais programas e tente novamente."),
                "Not Enough Memory" => Some("Memória insuficiente"),
                "The clipboard could not be opened." => Some("Não foi possível abrir a Área de Transferência."),
                "The clipboard could not be cleared." => Some("Não foi possível limpar a Área de Transferência."),
                "Not enough memory to copy the result." => Some("Não há memória suficiente para copiar o resultado."),
                "The clipboard memory could not be locked." => Some("Não foi possível bloquear a memória da Área de Transferência."),
                "The result could not be copied to the clipboard." => Some("Não foi possível copiar o resultado para a Área de Transferência."),
                "The clipboard text could not be read." => Some("Não foi possível ler o texto da Área de Transferência."),
                "Clipboard integration is currently implemented for Windows only." => Some("A integração com a Área de Transferência está implementada apenas no Windows."),
                "hlp-viewer.exe was not found. Place it beside the Calculator executable." => Some("hlp-viewer.exe não foi encontrado. Coloque-o ao lado do executável da Calculadora."),
                "hlp-viewer was not found. Place the native executable beside OpenCalc." => Some("hlp-viewer não foi encontrado. Coloque o executável nativo ao lado do OpenCalc."),
                "CALC.HLP was not found. Place CALC.HLP beside Calculator (or in the current directory); the Windows HELP directory is also checked." => Some("CALC.HLP não foi encontrado. Coloque CALC.HLP ao lado da Calculadora (ou no diretório atual); a pasta HELP do Windows também é verificada."),
                "The Help file for the selected language was not found. Keep the localized HLP/CNT files in the Help directory beside OpenCalc." => Some("O arquivo de Ajuda do idioma selecionado não foi encontrado. Mantenha os arquivos HLP/CNT localizados na pasta Help ao lado do OpenCalc."),
                _ => None,
            },
            Language::Spanish => match message {
                "Cannot divide by zero." => Some("No se puede dividir por cero."),
                "Invalid input for function." => Some("Entrada no válida para la función."),
                "Result of function is undefined." => Some("El resultado de la función no está definido."),
                "Result is too large." => Some("El resultado es demasiado grande."),
                "Result is too small." => Some("El resultado es demasiado pequeño."),
                "Missing digits after numeric base prefix." => Some("Faltan dígitos después del prefijo de base numérica."),
                "Invalid based integer" => Some("Entero de base no válido"),
                "Missing identifier" => Some("Falta un identificador"),
                "Invalid number." => Some("Número no válido."),
                "Invalid number" => Some("Número no válido"),
                "Missing closing parenthesis." => Some("Falta el paréntesis de cierre."),
                "Unknown operator." => Some("Operador desconocido."),
                "Calculator is in error state." => Some("La calculadora está en estado de error."),
                "Invalid integer" => Some("Entero no válido"),
                "Cannot open Clipboard." => Some("No se pudo abrir el Portapapeles."),
                "There is not enough memory for data.\rClose one or more programs, and then try again." => Some("No hay suficiente memoria para los datos.\rCierre uno o más programas e inténtelo de nuevo."),
                "Not Enough Memory" => Some("Memoria insuficiente"),
                "The clipboard could not be opened." => Some("No se pudo abrir el Portapapeles."),
                "The clipboard could not be cleared." => Some("No se pudo borrar el Portapapeles."),
                "Not enough memory to copy the result." => Some("No hay memoria suficiente para copiar el resultado."),
                "The clipboard memory could not be locked." => Some("No se pudo bloquear la memoria del Portapapeles."),
                "The result could not be copied to the clipboard." => Some("No se pudo copiar el resultado al Portapapeles."),
                "The clipboard text could not be read." => Some("No se pudo leer el texto del Portapapeles."),
                "Clipboard integration is currently implemented for Windows only." => Some("La integración con el Portapapeles está implementada actualmente solo para Windows."),
                "hlp-viewer.exe was not found. Place it beside the Calculator executable." => Some("No se encontró hlp-viewer.exe. Colóquelo junto al ejecutable de la Calculadora."),
                "hlp-viewer was not found. Place the native executable beside OpenCalc." => Some("No se encontró hlp-viewer. Coloque el ejecutable nativo junto a OpenCalc."),
                "CALC.HLP was not found. Place CALC.HLP beside Calculator (or in the current directory); the Windows HELP directory is also checked." => Some("No se encontró CALC.HLP. Coloque CALC.HLP junto a la Calculadora (o en el directorio actual); también se comprueba la carpeta HELP de Windows."),
                "The Help file for the selected language was not found. Keep the localized HLP/CNT files in the Help directory beside OpenCalc." => Some("No se encontró el archivo de Ayuda del idioma seleccionado. Mantenga los archivos HLP/CNT localizados en la carpeta Help junto a OpenCalc."),
                _ => None,
            },
        }
    }

    // Menu help strings are centralized too, even though Calculator has no status bar.

    pub const fn undo_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Αναίρεση της τελευταίας ενέργειας",
            Language::English => "Undo the last calculator action",
            Language::Portuguese => "Desfaz a última ação da calculadora",
            Language::Spanish => "Deshace la última acción de la calculadora",
        }
    }

    pub const fn redo_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Επανάληψη της τελευταίας αναιρεθείσας ενέργειας",
            Language::English => "Redo the last undone calculator action",
            Language::Portuguese => "Refaz a última ação desfeita da calculadora",
            Language::Spanish => "Rehace la última acción deshecha de la calculadora",
        }
    }

    pub const fn copy_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Αντιγραφή της εμφανιζόμενης τιμής",
            Language::English => "Copy the displayed value",
            Language::Portuguese => "Copia o valor exibido",
            Language::Spanish => "Copia el valor mostrado",
        }
    }

    pub const fn paste_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Υπολογισμός επικολλημένης έκφρασης",
            Language::English => "Evaluate a pasted expression",
            Language::Portuguese => "Avalia uma expressão colada",
            Language::Spanish => "Evalúa una expresión pegada",
        }
    }

    pub const fn scientific_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Μετάβαση στην επιστημονική λειτουργία",
            Language::English => "Switch to Scientific mode",
            Language::Portuguese => "Muda para o modo Científico",
            Language::Spanish => "Cambia al modo Científico",
        }
    }

    pub const fn standard_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Μετάβαση στη βασική λειτουργία",
            Language::English => "Switch to Standard mode",
            Language::Portuguese => "Muda para o modo Padrão",
            Language::Spanish => "Cambia al modo Estándar",
        }
    }

    pub const fn history_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Εμφάνιση ή απόκρυψη ιστορικού υπολογισμών",
            Language::English => "Show or hide the calculation history panel",
            Language::Portuguese => "Mostra ou oculta o painel de histórico de cálculos",
            Language::Spanish => "Muestra u oculta el panel del historial de cálculos",
        }
    }

    pub const fn language_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Αλλαγή της γλώσσας του περιβάλλοντος",
            Language::English => "Change the interface language",
            Language::Portuguese => "Altera o idioma da interface",
            Language::Spanish => "Cambia el idioma de la interfaz",
        }
    }

    pub const fn separator_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Επιλογή δεκαδικού συμβόλου",
            Language::English => "Choose the decimal separator",
            Language::Portuguese => "Escolhe o separador decimal",
            Language::Spanish => "Elige el separador decimal",
        }
    }

    pub const fn help_topics_help(self) -> &'static str {
        match self.language {
            Language::Greek => "Άνοιγμα βοήθειας αριθμομηχανής",
            Language::English => "Open Calculator Help",
            Language::Portuguese => "Abre a Ajuda da Calculadora",
            Language::Spanish => "Abre la Ayuda de la Calculadora",
        }
    }
}
#[cfg(test)]
mod error_localization_tests {
    use super::*;
    use crate::errors::{
        CANNOT_OPEN_CLIPBOARD, DIVIDE_BY_ZERO, FUNCTION_UNDEFINED,
        INVALID_FUNCTION_INPUT, NOT_ENOUGH_MEMORY_FOR_DATA, RESULT_TOO_LARGE,
        RESULT_TOO_SMALL, STARTUP_NOT_ENOUGH_MEMORY,
    };

    #[test]
    fn undo_redo_shortcuts_are_localized_without_losing_accelerators() {
        for language in [Language::English, Language::Portuguese, Language::Spanish, Language::Greek] {
            let strings = Strings::new(language);
            assert!(strings.undo().ends_with("\tCtrl+Z"));
            assert!(strings.redo().ends_with("\tCtrl+Y"));
            assert!(!strings.undo_help().is_empty());
            assert!(!strings.redo_help().is_empty());
        }
    }

    #[test]
    fn history_panel_strings_exist_in_every_language() {
        for language in [Language::English, Language::Portuguese, Language::Spanish, Language::Greek] {
            let strings = Strings::new(language);
            assert!(!strings.history().is_empty());
            assert!(!strings.history_title().is_empty());
            assert!(!strings.clear_history().is_empty());
            assert!(!strings.history_help().is_empty());
        }
    }

    #[test]
    fn graph_panel_strings_exist_in_every_language() {
        for language in [Language::English, Language::Portuguese, Language::Spanish, Language::Greek] {
            let strings = Strings::new(language);
            for text in [
                strings.graph(),
                strings.graph_help(),
                strings.graph_function(),
                strings.graph_plot(),
                strings.graph_clear(),
                strings.graph_export(),
                strings.graph_roots_not_plotted(),
                strings.graph_roots_visible(),
                strings.graph_no_roots(),
                strings.graph_infinite_roots(),
                strings.graph_roots_unreliable(),
                strings.graph_export_title(),
                strings.graph_export_filter(),
                strings.graph_export_local_file_required(),
                strings.graph_export_window_identifier_error(),
                strings.graph_export_no_destination(),
                strings.save(),
                strings.cancel(),
                strings.graph_export_error(),
                strings.graph_plot_error(),
            ] {
                assert!(!text.is_empty(), "missing graph text for {language:?}");
            }
        }
    }

    #[test]
    fn every_recovered_error_string_has_all_three_languages() {
        let messages = [
            DIVIDE_BY_ZERO,
            INVALID_FUNCTION_INPUT,
            FUNCTION_UNDEFINED,
            RESULT_TOO_LARGE,
            RESULT_TOO_SMALL,
            CANNOT_OPEN_CLIPBOARD,
            NOT_ENOUGH_MEMORY_FOR_DATA,
            STARTUP_NOT_ENOUGH_MEMORY,
        ];
        for language in [Language::English, Language::Portuguese, Language::Spanish, Language::Greek] {
            let strings = Strings::new(language);
            for message in messages {
                assert!(strings.runtime_message(message).is_some(), "missing {language:?}: {message}");
            }
        }
    }
}


impl Strings {
    pub const fn financial(self) -> &'static str {
        match self.language {
            Language::English => "&Financial", Language::Portuguese => "&Financeira",
            Language::Spanish => "&Financiera", Language::Greek => "&Οικονομική",
        }
    }
    pub fn financial_key(self, key: crate::finance::Key, begin: bool) -> &'static str {
        use crate::finance::{Key, Register};
        let index = match key {
            Key::Register(Register::N) => 0, Key::Register(Register::Interest) => 1,
            Key::Register(Register::Pv) => 2, Key::Register(Register::Pmt) => 3,
            Key::Register(Register::Fv) => 4, Key::Compute => 5, Key::Recall => 6,
            Key::BeginEnd => if begin { 8 } else { 7 }, Key::Clear => 9,
        };
        let labels = match self.language {
            Language::English => ["Periods (N)", "Interest % (I%)", "Present value (PV)", "Payment (PMT)", "Future value (FV)", "Calculate (CPT)", "Recall (RCL)", "Payment: End", "Payment: Start", "Clear finance"],
            Language::Portuguese => ["Períodos (N)", "Juros % (I%)", "Valor presente (PV)", "Parcela (PMT)", "Valor futuro (FV)", "Calcular (CPT)", "Consultar (RCL)", "Parcela: fim", "Parcela: início", "Limpar finanças"],
            Language::Spanish => ["Períodos (N)", "Interés % (I%)", "Valor actual (PV)", "Cuota (PMT)", "Valor futuro (FV)", "Calcular (CPT)", "Consultar (RCL)", "Cuota: final", "Cuota: inicio", "Borrar finanzas"],
            Language::Greek => ["Περίοδοι (N)", "Επιτόκιο % (I%)", "Παρούσα αξία (PV)", "Δόση (PMT)", "Μελλοντική αξία\n(FV)", "Υπολογισμός (CPT)", "Ανάκληση (RCL)", "Δόση: τέλος", "Δόση: αρχή", "Εκκαθάριση"],
        };
        labels[index]
    }

}

impl Strings {
    pub fn extra_message(self, message: &str) -> Option<&'static str> {
        let values = match message {
            "Invalid financial input: N must be positive; I% must exceed -100." => ["Invalid financial input: N must be positive; I% must exceed -100.", "Entrada financeira inválida: N deve ser positivo; I% deve ser maior que -100.", "Entrada financiera no válida: N debe ser positivo; I% debe superar -100.", "Μη έγκυρη οικονομική είσοδος: N θετικό, I% μεγαλύτερο από -100."],
            "No finite financial solution for these cash flows." => ["No finite financial solution for these cash flows.", "Não há solução financeira finita para esses fluxos de caixa.", "No hay solución financiera finita para estos flujos de caja.", "Δεν υπάρχει πεπερασμένη λύση για αυτές τις ταμειακές ροές."],
            "Interest rate is undefined for zero cash flows." => ["Interest rate is undefined for zero cash flows.", "A taxa de juros é indefinida para fluxos de caixa nulos.", "El tipo de interés no está definido para flujos de caja nulos.", "Το επιτόκιο δεν ορίζεται για μηδενικές ταμειακές ροές."],
            "No unique interest rate found in the supported range." => ["No unique interest rate found in the supported range.", "Nenhuma taxa de juros única no intervalo suportado.", "No se encontró un interés único en el intervalo admitido.", "Δεν βρέθηκε μοναδικό επιτόκιο στο υποστηριζόμενο εύρος."],
            "These cash flows have multiple interest rates." => ["These cash flows have multiple interest rates.", "Esses fluxos de caixa têm várias taxas de juros.", "Estos flujos de caja tienen varios tipos de interés.", "Αυτές οι ταμειακές ροές έχουν πολλαπλά επιτόκια."],
            "Alt shortcuts are reserved for menu navigation." => ["Alt shortcuts are reserved for menu navigation.", "Atalhos com Alt são reservados para os menus.", "Los atajos con Alt están reservados para los menús.", "Οι συντομεύσεις Alt προορίζονται για τα μενού."],
            "Defaults restored in this dialog. Save to apply them." => ["Defaults restored in this dialog. Save to apply them.", "Padrões restaurados. Salve para aplicar.", "Valores predeterminados restaurados. Guarde para aplicar.", "Οι προεπιλογές επανήλθαν. Αποθηκεύστε για εφαρμογή."],
            "Preset loaded. Save to apply it to OpenCalc." => ["Preset loaded. Save to apply it to OpenCalc.", "Predefinição carregada. Salve para aplicar ao OpenCalc.", "Preajuste cargado. Guarde para aplicarlo a OpenCalc.", "Η προεπιλογή φορτώθηκε. Αποθηκεύστε για εφαρμογή."],
            "Preset saved" => ["Preset saved", "Predefinição salva", "Preajuste guardado", "Η προεπιλογή αποθηκεύτηκε"],
            "Preset deleted." => ["Preset deleted.", "Predefinição excluída.", "Preajuste eliminado.", "Η προεπιλογή διαγράφηκε."],
            "Preset list refreshed." => ["Preset list refreshed.", "Lista de predefinições atualizada.", "Lista de preajustes actualizada.", "Η λίστα προεπιλογών ανανεώθηκε."],
            "Choose a preset to delete." => ["Choose a preset to delete.", "Escolha uma predefinição para excluir.", "Elija un preajuste para eliminar.", "Επιλέξτε προεπιλογή για διαγραφή."],
            "Enter a shortcut preset name." => ["Enter a shortcut preset name.", "Digite um nome para a predefinição de atalhos.", "Introduzca un nombre para el preajuste de atajos.", "Εισαγάγετε όνομα προεπιλογής συντομεύσεων."],
            "Preset names may not contain path or filename-reserved characters." => ["Preset names may not contain path or filename-reserved characters.", "O nome não pode conter caminhos ou caracteres reservados para arquivos.", "El nombre no puede contener rutas ni caracteres reservados para archivos.", "Το όνομα δεν μπορεί να περιέχει διαδρομές ή δεσμευμένους χαρακτήρες."],
            "Incomplete shortcut settings" => ["Incomplete shortcut settings", "Configurações de atalhos incompletas", "Configuración de atajos incompleta", "Ελλιπείς ρυθμίσεις συντομεύσεων"],
            "Back" => ["Back", "Apagar", "Borrar", "Διαγραφή"],
            "Unknown key" => ["Unknown key", "Tecla desconhecida", "Tecla desconocida", "Άγνωστο πλήκτρο"],
            "Unable to read shortcut preset" => ["Unable to read shortcut preset", "Não foi possível ler a predefinição", "No se pudo leer el preajuste", "Αδυναμία ανάγνωσης προεπιλογής"],
            "Invalid shortcut preset" => ["Invalid shortcut preset", "Predefinição inválida", "Preajuste no válido", "Μη έγκυρη προεπιλογή"],
            "Unable to create shortcut preset folder" => ["Unable to create shortcut preset folder", "Não foi possível criar a pasta de predefinições", "No se pudo crear la carpeta de preajustes", "Αδυναμία δημιουργίας φακέλου προεπιλογών"],
            "Unable to save shortcut preset" => ["Unable to save shortcut preset", "Não foi possível salvar a predefinição", "No se pudo guardar el preajuste", "Αδυναμία αποθήκευσης προεπιλογής"],
            "Unable to delete shortcut preset" => ["Unable to delete shortcut preset", "Não foi possível excluir a predefinição", "No se pudo eliminar el preajuste", "Αδυναμία διαγραφής προεπιλογής"],
            "Use Ctrl and/or Shift, followed by a key (write Plus for +)" => ["Use Ctrl and/or Shift, followed by a key (write Plus for +)", "Use Ctrl e/ou Shift, seguidos de uma tecla (Plus para +)", "Use Ctrl y/o Mayús, seguidos de una tecla (Plus para +)", "Χρησιμοποιήστε Ctrl ή/και Shift και ένα πλήκτρο (Plus για +)"],
            _ => return None,
        };
        Some(values[self.language as usize])
    }
    pub fn shortcut_label(self, def: &crate::shortcuts::ShortcutDef) -> &'static str {
        if self.language == Language::English { return def.label; }
        let labels = match def.id {
            "clear" => ["Limpar cálculo (C)", "Borrar cálculo (C)", "Εκκαθάριση υπολογισμού (C)"],
            "clear_entry" => ["Limpar entrada (CE)", "Borrar entrada (CE)", "Εκκαθάριση εισόδου (CE)"],
            "back" => ["Apagar último dígito", "Borrar último dígito", "Διαγραφή τελευταίου ψηφίου"],
            "equals" => ["Igual", "Igual", "Ίσον"],
            "sign" => ["Trocar sinal", "Cambiar signo", "Αλλαγή προσήμου"],
            "decimal" => ["Separador decimal", "Separador decimal", "Δεκαδικό σύμβολο"],
            "add" => ["Somar", "Sumar", "Πρόσθεση"],
            "subtract" => ["Subtrair", "Restar", "Αφαίρεση"],
            "multiply" => ["Multiplicar / ** para potência", "Multiplicar / ** para potencia", "Πολλαπλασιασμός / ** για δύναμη"],
            "numpad_multiply" => ["Multiplicar (teclado numérico)", "Multiplicar (teclado numérico)", "Πολλαπλασιασμός (αριθμητικό)"],
            "divide" => ["Dividir", "Dividir", "Διαίρεση"],
            "percent" => ["Porcentagem / resto científico", "Porcentaje / resto científico", "Ποσοστό / επιστημονικό υπόλοιπο"],
            "square" => ["Raiz quadrada / quadrado científico", "Raíz cuadrada / cuadrado científico", "Τετραγωνική ρίζα / τετράγωνο"],
            "reciprocal" => ["Inverso (1/x)", "Inverso (1/x)", "Αντίστροφος (1/x)"],
            "copy" => ["Copiar", "Copiar", "Αντιγραφή"],
            "paste" => ["Colar", "Pegar", "Επικόλληση"],
            "undo" => ["Desfazer", "Deshacer", "Αναίρεση"],
            "redo" => ["Refazer", "Rehacer", "Επανάληψη"],
            "help" => ["Ajuda", "Ayuda", "Βοήθεια"],
            "memory_clear" => ["Limpar memória", "Borrar memoria", "Εκκαθάριση μνήμης"],
            "memory_recall" => ["Consultar memória", "Consultar memoria", "Ανάκληση μνήμης"],
            "memory_store" => ["Guardar na memória", "Guardar en memoria", "Αποθήκευση στη μνήμη"],
            "memory_add" => ["Somar à memória", "Sumar a memoria", "Προσθήκη στη μνήμη"],
            "open" => ["Abrir parêntese", "Abrir paréntesis", "Αριστερή παρένθεση"],
            "close" => ["Fechar parêntese", "Cerrar paréntesis", "Δεξιά παρένθεση"],
            "power" => ["Potência (x^y)", "Potencia (x^y)", "Δύναμη (x^y)"],
            "sin" => ["Seno", "Seno", "Ημίτονο"],
            "cos" => ["Cosseno", "Coseno", "Συνημίτονο"],
            "tan" => ["Tangente", "Tangente", "Εφαπτομένη"],
            "ln" => ["Logaritmo natural", "Logaritmo natural", "Φυσικός λογάριθμος"],
            "log" => ["Logaritmo", "Logaritmo", "Λογάριθμος"],
            "dms" => ["Graus / minutos / segundos", "Grados / minutos / segundos", "Μοίρες / λεπτά / δευτερόλεπτα"],
            "exp" => ["Digitar expoente", "Introducir exponente", "Εισαγωγή εκθέτη"],
            "pi" => ["Pi", "Pi", "Πι"],
            "inv" => ["Alternar inversa", "Alternar inversa", "Εναλλαγή αντίστροφης"],
            "hyp" => ["Alternar hiperbólica", "Alternar hiperbólica", "Εναλλαγή υπερβολικής"],
            "fe" => ["Alternar notação F-E", "Alternar notación F-E", "Εναλλαγή συμβολισμού F-E"],
            "factorial" => ["Fatorial", "Factorial", "Παραγοντικό"],
            "cube" => ["Cubo", "Cubo", "Κύβος"],
            "and" => ["E bit a bit (AND)", "Y bit a bit (AND)", "Λογικό ΚΑΙ (AND)"],
            "or" => ["OU bit a bit (OR)", "O bit a bit (OR)", "Λογικό Ή (OR)"],
            "xor" => ["OU exclusivo (XOR)", "O exclusivo (XOR)", "Αποκλειστικό Ή (XOR)"],
            "lsh" => ["Deslocar à esquerda", "Desplazar a la izquierda", "Ολίσθηση αριστερά"],
            "not" => ["NÃO bit a bit (NOT)", "NO bit a bit (NOT)", "Λογικό ΟΧΙ (NOT)"],
            "int" => ["Parte inteira", "Parte entera", "Ακέραιο μέρος"],
            "stats" => ["Abrir estatística", "Abrir estadísticas", "Άνοιγμα στατιστικών"],
            "stats_data" => ["Estatística: adicionar dado", "Estadísticas: añadir dato", "Στατιστικά: προσθήκη τιμής"],
            "stats_average" => ["Estatística: média", "Estadísticas: media", "Στατιστικά: μέσος όρος"],
            "stats_sum" => ["Estatística: soma", "Estadísticas: suma", "Στατιστικά: άθροισμα"],
            "stats_deviation" => ["Estatística: desvio padrão", "Estadísticas: desviación típica", "Στατιστικά: τυπική απόκλιση"],
            "degrees" => ["Graus / Dword", "Grados / Dword", "Μοίρες / Dword"],
            "word" => ["Radianos / Word", "Radianes / Word", "Ακτίνια / Word"],
            "grads" => ["Grados / Byte", "Gradianes / Byte", "Βαθμοί / Byte"],
            "hex" => ["Base hexadecimal", "Base hexadecimal", "Δεκαεξαδική βάση"],
            "radians_decimal" => ["Base decimal", "Base decimal", "Δεκαδική βάση"],
            "oct" => ["Base octal", "Base octal", "Οκταδική βάση"],
            "bin" => ["Base binária", "Base binaria", "Δυαδική βάση"],
            "digit0" => ["Dígito 0", "Dígito 0", "Ψηφίο 0"],
            "digit1" => ["Dígito 1", "Dígito 1", "Ψηφίο 1"],
            "digit2" => ["Dígito 2", "Dígito 2", "Ψηφίο 2"],
            "digit3" => ["Dígito 3", "Dígito 3", "Ψηφίο 3"],
            "digit4" => ["Dígito 4", "Dígito 4", "Ψηφίο 4"],
            "digit5" => ["Dígito 5", "Dígito 5", "Ψηφίο 5"],
            "digit6" => ["Dígito 6", "Dígito 6", "Ψηφίο 6"],
            "digit7" => ["Dígito 7", "Dígito 7", "Ψηφίο 7"],
            "digit8" => ["Dígito 8", "Dígito 8", "Ψηφίο 8"],
            "digit9" => ["Dígito 9", "Dígito 9", "Ψηφίο 9"],
            "hex_a" => ["Dígito hexadecimal A", "Dígito hexadecimal A", "Δεκαεξαδικό ψηφίο A"],
            "hex_b" => ["Dígito hexadecimal B", "Dígito hexadecimal B", "Δεκαεξαδικό ψηφίο B"],
            "hex_c" => ["Dígito hexadecimal C", "Dígito hexadecimal C", "Δεκαεξαδικό ψηφίο C"],
            "hex_d" => ["Dígito hexadecimal D", "Dígito hexadecimal D", "Δεκαεξαδικό ψηφίο D"],
            "hex_e" => ["Dígito hexadecimal E", "Dígito hexadecimal E", "Δεκαεξαδικό ψηφίο E"],
            "hex_f" => ["Dígito hexadecimal F", "Dígito hexadecimal F", "Δεκαεξαδικό ψηφίο F"],
            _ => return def.label,
        };
        labels[self.language as usize - 1]
    }
    pub fn diagnostic(self, message: &str) -> String {
        if let Some(text) = self.runtime_message(message) { return text.to_owned(); }
        let mut result = message.to_owned();
        for def in crate::shortcuts::DEFINITIONS {
            result = result.replace(def.label, self.shortcut_label(def));
        }
        for source in ["Preset saved","Incomplete shortcut settings","Back","Unknown key","Unable to read shortcut preset","Invalid shortcut preset","Unable to create shortcut preset folder","Unable to save shortcut preset","Unable to delete shortcut preset","Use Ctrl and/or Shift, followed by a key (write Plus for +)"] {
            if let Some(text) = self.extra_message(source) { result = result.replace(source, text); }
        }
        let (assigned, and) = match self.language {
            Language::English => (" is assigned to both ", " and "),
            Language::Portuguese => (" está atribuída a ", " e "),
            Language::Spanish => (" está asignada a ", " y "),
            Language::Greek => (" έχει αντιστοιχιστεί στα ", " και "),
        };
        if result.contains(" is assigned to both ") { result = result.replace(" is assigned to both ", assigned).replace(" and ", and); }
        result
    }
}

impl Strings {
    pub fn hp_error(self,code:u8)->&'static str {
        let index=match self.language {Language::English=>0,Language::Portuguese=>1,Language::Spanish=>2,Language::Greek=>3};
        (match code {
            0=>["Error 0: invalid arithmetic input","Erro 0: entrada aritmética inválida","Error 0: entrada aritmética no válida","Σφάλμα 0: μη έγκυρη αριθμητική είσοδος"],
            2=>["Error 2: insufficient or invalid statistics","Erro 2: dados estatísticos insuficientes ou inválidos","Error 2: datos estadísticos insuficientes o no válidos","Σφάλμα 2: ανεπαρκή ή μη έγκυρα στατιστικά δεδομένα"],
            4=>["Error 4: invalid program line or full memory","Erro 4: linha de programa inválida ou memória cheia","Error 4: línea de programa no válida o memoria llena","Σφάλμα 4: μη έγκυρη γραμμή προγράμματος ή πλήρης μνήμη"],
            5=>["Error 5: invalid financial input","Erro 5: entrada financeira inválida","Error 5: entrada financiera no válida","Σφάλμα 5: μη έγκυρα οικονομικά δεδομένα"],
            6=>["Error 6: invalid register or cash-flow count","Erro 6: registrador ou quantidade de fluxos inválida","Error 6: registro o cantidad de flujos no válidos","Σφάλμα 6: μη έγκυρος καταχωρητής ή αριθμός χρηματοροών"],
            7=>["Error 7: no solution found; try another rate estimate","Erro 7: solução não encontrada; tente outra estimativa de taxa","Error 7: no se encontró solución; pruebe otra estimación de tasa","Σφάλμα 7: δεν βρέθηκε λύση· δοκιμάστε άλλη εκτίμηση επιτοκίου"],
            _=>["Error 8: invalid date or date range","Erro 8: data ou intervalo de datas inválido","Error 8: fecha o intervalo de fechas no válidos","Σφάλμα 8: μη έγκυρη ημερομηνία ή διάστημα ημερομηνιών"],
        })[index]
    }

    pub const fn financial_guide(self) -> &'static str {
        match self.language {
            Language::English => "Financial mode uses RPN: enter the first number, press ENTER, enter the second, then choose an operator. Example: 2 ENTER 3 + gives 5. The four stack levels are X (display), Y, Z and T.\n\nPress f or g to show that layer's functions on the buttons. The f functions use dark amber; g functions use dark teal. Select a function to return to the normal labels. Right-click any key and choose What's This? for all its functions.\n\nEnter known values followed by n, i, PV, PMT or FV. Press the unknown register's key after the last known register to solve it. Cash paid is negative; cash received is positive. i is a percentage per period. Example: 360 n, 6 g i, 200000 PV, 0 FV, PMT gives -1199.10.\n\nUse f FIN to clear financial registers. g BEG / g END selects payment timing. ENTER on the keyboard is the RPN ENTER key. F/G selects f/g; N/I/P/M/V selects n/i/PV/PMT/FV; S/R selects STO/RCL; X selects EEX.\n\nf P/R enters program recording. f PRGM clears the program. Record keys, then f P/R returns to calculation. R/S runs or stops; SST steps; g GTO followed by two digits branches; g GTO . followed by two digits moves the program pointer. Any key stops a running program. Programs and registers are remembered when the application closes. Standard and Scientific retain their ordinary entry rules.\n\nBack deletes the last digit during entry. CE clears the displayed entry without erasing financial registers. The date format indicator appears only with the g layer: M.DY means month/day/year; D.MY means day/month/year.",
            Language::Portuguese => "O modo financeiro usa RPN: digite o primeiro número, pressione ENTER, digite o segundo e escolha um operador. Exemplo: 2 ENTER 3 + resulta em 5. A pilha tem quatro níveis: X (visor), Y, Z e T.\n\nPressione f ou g para mostrar as funções dessa camada nos botões. As funções f usam âmbar escuro; as funções g usam azul-petróleo escuro. Selecione uma função para voltar aos rótulos normais. Clique com o botão direito em uma tecla e escolha O que é isto? para conhecer todas as funções.\n\nDigite cada valor conhecido seguido de n, i, PV, PMT ou FV. Após o último registrador conhecido, pressione a tecla do registrador desconhecido para calculá-lo. Pagamentos são negativos; recebimentos são positivos. i é a porcentagem de juros por período. Exemplo: 360 n, 6 g i, 200000 PV, 0 FV, PMT resulta em -1199,10.\n\nUse f FIN para limpar os registradores financeiros. g BEG / g END seleciona o momento dos pagamentos. ENTER no teclado corresponde a ENTER em RPN. F/G seleciona f/g; N/I/P/M/V seleciona n/i/PV/PMT/FV; S/R seleciona STO/RCL; X seleciona EEX.\n\nf P/R inicia a gravação de programa. f PRGM apaga o programa. Grave as teclas e pressione f P/R para voltar ao cálculo. R/S executa ou para; SST executa uma instrução; g GTO seguido de dois dígitos desvia; g GTO . seguido de dois dígitos posiciona o programa. Qualquer tecla interrompe a execução. Programas e registradores são lembrados ao fechar o aplicativo. Os modos padrão e científico mantêm suas regras de entrada.\n\nApagar remove o último dígito durante a entrada. CE limpa a entrada exibida sem apagar os registradores financeiros. O indicador de formato de data aparece apenas na camada g: M.DY significa mês/dia/ano; D.MY significa dia/mês/ano.",
            Language::Spanish => "El modo financiero usa RPN: introduzca el primer número, pulse ENTER, introduzca el segundo y elija un operador. Ejemplo: 2 ENTER 3 + da 5. La pila tiene cuatro niveles: X (pantalla), Y, Z y T.\n\nPulse f o g para mostrar las funciones de esa capa en los botones. Las funciones f usan ámbar oscuro; las funciones g usan verde azulado oscuro. Elija una función para volver a las etiquetas normales. Haga clic derecho en una tecla y elija ¿Qué es esto? para conocer todas sus funciones.\n\nIntroduzca cada valor conocido seguido de n, i, PV, PMT o FV. Después del último registro conocido, pulse la tecla del registro desconocido para calcularlo. Los pagos son negativos; los cobros son positivos. i es el porcentaje de interés por período. Ejemplo: 360 n, 6 g i, 200000 PV, 0 FV, PMT da -1199,10.\n\nUse f FIN para borrar los registros financieros. g BEG / g END selecciona el momento de los pagos. ENTER en el teclado corresponde a ENTER en RPN. F/G selecciona f/g; N/I/P/M/V selecciona n/i/PV/PMT/FV; S/R selecciona STO/RCL; X selecciona EEX.\n\nf P/R inicia la grabación del programa. f PRGM borra el programa. Grabe las teclas y pulse f P/R para volver al cálculo. R/S ejecuta o detiene; SST ejecuta una instrucción; g GTO seguido de dos dígitos salta; g GTO . seguido de dos dígitos sitúa el programa. Cualquier tecla detiene la ejecución. Los programas y registros se recuerdan al cerrar la aplicación. Los modos estándar y científico conservan sus reglas de entrada.\n\nBorrar elimina el último dígito durante la entrada. CE borra la entrada mostrada sin borrar los registros financieros. El indicador de fecha aparece solo en la capa g: M.DY significa mes/día/año; D.MY significa día/mes/año.",
            Language::Greek => "Η οικονομική λειτουργία χρησιμοποιεί RPN: εισαγάγετε τον πρώτο αριθμό, πατήστε ENTER, εισαγάγετε τον δεύτερο και επιλέξτε πράξη. Παράδειγμα: 2 ENTER 3 + δίνει 5. Η στοίβα έχει τέσσερα επίπεδα: X (οθόνη), Y, Z και T.\n\nΠατήστε f ή g για να εμφανιστούν οι αντίστοιχες λειτουργίες στα πλήκτρα. Οι λειτουργίες f έχουν σκούρο κεχριμπαρένιο χρώμα και οι g σκούρο γαλαζοπράσινο. Επιλέξτε λειτουργία για επιστροφή στις κανονικές επιγραφές. Κάντε δεξί κλικ σε ένα πλήκτρο και επιλέξτε Τι είναι αυτό; για όλες τις λειτουργίες του.\n\nΕισαγάγετε κάθε γνωστή τιμή και πατήστε n, i, PV, PMT ή FV. Μετά τον τελευταίο γνωστό καταχωρητή, πατήστε το πλήκτρο του αγνώστου για υπολογισμό. Οι πληρωμές είναι αρνητικές και οι εισπράξεις θετικές. Το i είναι ποσοστό επιτοκίου ανά περίοδο. Παράδειγμα: 360 n, 6 g i, 200000 PV, 0 FV, PMT δίνει -1199,10.\n\nΤο f FIN μηδενίζει τους οικονομικούς καταχωρητές. Τα g BEG / g END επιλέγουν τον χρόνο πληρωμών. Το ENTER του πληκτρολογίου αντιστοιχεί στο ENTER της RPN. F/G: f/g· N/I/P/M/V: n/i/PV/PMT/FV· S/R: STO/RCL· X: EEX.\n\nΤο f P/R αρχίζει την καταγραφή προγράμματος. Το f PRGM διαγράφει το πρόγραμμα. Καταγράψτε πλήκτρα και πατήστε f P/R για επιστροφή στους υπολογισμούς. R/S: εκτέλεση ή διακοπή· SST: ένα βήμα· g GTO και δύο ψηφία: διακλάδωση· g GTO . και δύο ψηφία: τοποθέτηση δείκτη. Οποιοδήποτε πλήκτρο διακόπτει την εκτέλεση. Τα προγράμματα και οι καταχωρητές διατηρούνται μετά το κλείσιμο. Η τυπική και η επιστημονική λειτουργία διατηρούν τους κανόνες εισαγωγής τους.\n\nΗ Διαγραφή αφαιρεί το τελευταίο ψηφίο κατά την εισαγωγή. Το CE μηδενίζει την εμφανιζόμενη τιμή χωρίς διαγραφή οικονομικών καταχωρητών. Η μορφή ημερομηνίας εμφανίζεται μόνο στη λειτουργία g: M.DY σημαίνει μήνας/ημέρα/έτος και D.MY ημέρα/μήνας/έτος.",
        }
    }

}

#[cfg(test)]
mod financial_translation_tests {
    use super::*;
    #[test]
    fn financial_controls_and_errors_are_translated_in_every_language() {
        use crate::finance::{Key, Register};
        for lang in [Language::English, Language::Portuguese, Language::Spanish, Language::Greek] {
            assert_eq!(Language::parse(lang.code()), Some(lang));
            let strings = Strings::new(lang);
            for key in [Key::Compute,Key::Recall,Key::BeginEnd,Key::Clear] {
                assert!(!strings.financial_key(key,false).is_empty());
            }
            for reg in Register::ALL { assert!(strings.financial_key(Key::Register(reg),false).contains(reg.label())); }
            assert!(strings.financial_guide().contains("PV"));
            for def in crate::shortcuts::DEFINITIONS { assert!(!strings.shortcut_label(def).is_empty()); }
            assert!(strings.runtime_message("No finite financial solution for these cash flows.").is_some());
            assert_eq!(crate::flags::rgba(lang).len(), (crate::flags::WIDTH*crate::flags::HEIGHT*4) as usize);
        }
        assert_eq!(Language::parse("pt-BR"), Some(Language::Portuguese));
        assert_eq!(Language::parse("el-GR"), Some(Language::Greek));
    }
}

impl Strings {
    pub const fn statistics_buttons(self) -> [&'static str; 4] {
        match self.language {
            Language::English => ["Return", "Load", "Del", "Clear"],
            Language::Portuguese => ["Voltar", "Ler", "Exc.", "Limpar"],
            Language::Spanish => ["Volver", "Cargar", "Borrar", "Todo"],
            Language::Greek => ["Πίσω", "Φόρτ.", "Διαγρ.", "Όλα"],
        }
    }
}
