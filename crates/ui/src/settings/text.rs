//! The words of the settings window, in the languages the app comes with.

/// Key, Portuguese, English, Spanish.
const TEXTS: &[(&str, [&str; 3])] = &[
    ("look", ["Aparência", "Appearance", "Apariencia"]),
    ("window", ["Janela", "Window", "Ventana"]),
    ("camera", ["Câmera", "Camera", "Cámara"]),
    ("shortcuts", ["Atalhos", "Shortcuts", "Atajos"]),
    ("language", ["Idioma", "Language", "Idioma"]),
    ("theme", ["Tema", "Theme", "Tema"]),
    (
        "adjustments",
        [
            "Ajustes em qualquer tema",
            "On top of any theme",
            "Ajustes en cualquier tema",
        ],
    ),
    (
        "borderWidth",
        ["Espessura da borda", "Border width", "Grosor del borde"],
    ),
    (
        "borderColor",
        ["Cor da borda", "Border color", "Color del borde"],
    ),
    (
        "textColor",
        ["Cor do texto", "Text color", "Color del texto"],
    ),
    ("fromTheme", ["A do tema", "From the theme", "El del tema"]),
    ("customThemes", ["Meus temas", "My themes", "Mis temas"]),
    ("addTheme", ["Adicionar tema", "Add theme", "Añadir tema"]),
    ("newTheme", ["Novo tema", "New theme", "Tema nuevo"]),
    ("name", ["Nome", "Name", "Nombre"]),
    ("size", ["Tamanho", "Size", "Tamaño"]),
    ("small", ["Pequena", "Small", "Pequeña"]),
    ("large", ["Grande", "Large", "Grande"]),
    ("width", ["Largura", "Width", "Ancho"]),
    ("height", ["Altura", "Height", "Alto"]),
    ("shadow", ["Sombra", "Shadow", "Sombra"]),
    ("shapes", ["Formas", "Shapes", "Formas"]),
    (
        "shapesHint",
        [
            "Cada forma é um valor de clip-path do CSS. A primeira é a que aparece ao abrir.",
            "Each shape is a CSS clip-path value. The first one shows when the app opens.",
            "Cada forma es un valor de clip-path de CSS. La primera aparece al abrir.",
        ],
    ),
    ("shape", ["Forma", "Shape", "Forma"]),
    ("addShape", ["Adicionar forma", "Add shape", "Añadir forma"]),
    ("remove", ["Remover", "Remove", "Quitar"]),
    (
        "image",
        [
            "Imagem ao abrir",
            "Image when the app opens",
            "Imagen al abrir",
        ],
    ),
    ("mirrored", ["Espelhada", "Mirrored", "Reflejada"]),
    ("zoom", ["Zoom", "Zoom", "Zoom"]),
    ("position", ["Posição (%)", "Position (%)", "Posición (%)"]),
    ("horizontal", ["Horizontal", "Horizontal", "Horizontal"]),
    ("vertical", ["Vertical", "Vertical", "Vertical"]),
    ("capture", ["Captura", "Capture", "Captura"]),
    (
        "captureHint",
        [
            "Sua câmera usa o modo mais próximo que tiver.",
            "Your camera uses the closest mode it has.",
            "Tu cámara usa el modo más cercano que tenga.",
        ],
    ),
    ("resolution", ["Resolução", "Resolution", "Resolución"]),
    (
        "frameRate",
        [
            "Quadros por segundo",
            "Frames per second",
            "Fotogramas por segundo",
        ],
    ),
    (
        "shortcutsHint",
        [
            "Clique em um atalho e aperte as novas teclas. Esc cancela.",
            "Click a shortcut and press the new keys. Esc cancels.",
            "Haz clic en un atajo y pulsa las nuevas teclas. Esc cancela.",
        ],
    ),
    (
        "everywhere",
        ["Em qualquer app", "In any app", "En cualquier app"],
    ),
    (
        "focused",
        [
            "Com a câmera em foco",
            "While the camera is focused",
            "Con la cámara enfocada",
        ],
    ),
    (
        "pressKeys",
        ["Aperte as teclas", "Press the keys", "Pulsa las teclas"],
    ),
    ("moveUp", ["Mover para cima", "Move up", "Mover arriba"]),
    ("moveDown", ["Mover para baixo", "Move down", "Mover abajo"]),
    (
        "moveLeft",
        ["Mover para a esquerda", "Move left", "Mover a la izquierda"],
    ),
    (
        "moveRight",
        ["Mover para a direita", "Move right", "Mover a la derecha"],
    ),
    (
        "toggleSize",
        ["Trocar o tamanho", "Toggle size", "Cambiar el tamaño"],
    ),
    (
        "hide",
        ["Mostrar ou esconder", "Show or hide", "Mostrar u ocultar"],
    ),
    ("zoomIn", ["Aproximar", "Zoom in", "Acercar"]),
    ("zoomOut", ["Afastar", "Zoom out", "Alejar"]),
    (
        "resetZoom",
        [
            "Voltar o zoom para 1",
            "Reset zoom to 1",
            "Volver el zoom a 1",
        ],
    ),
    (
        "offsetUp",
        ["Subir a imagem", "Shift image up", "Subir la imagen"],
    ),
    (
        "offsetDown",
        ["Descer a imagem", "Shift image down", "Bajar la imagen"],
    ),
    (
        "offsetLeft",
        [
            "Imagem para a esquerda",
            "Shift image left",
            "Imagen a la izquierda",
        ],
    ),
    (
        "offsetRight",
        [
            "Imagem para a direita",
            "Shift image right",
            "Imagen a la derecha",
        ],
    ),
    ("mirror", ["Espelhar", "Mirror", "Reflejar"]),
    (
        "nextShape",
        ["Próxima forma", "Next shape", "Siguiente forma"],
    ),
    (
        "nextCamera",
        ["Próxima câmera", "Next camera", "Siguiente cámara"],
    ),
    (
        "openSettings",
        [
            "Abrir as preferências",
            "Open settings",
            "Abrir las preferencias",
        ],
    ),
    ("openFile", ["Abrir JSON", "Open JSON", "Abrir JSON"]),
    (
        "resetAll",
        ["Resetar tudo…", "Reset all…", "Reiniciar todo…"],
    ),
    ("save", ["Salvar", "Save", "Guardar"]),
    ("saved", ["Salvo", "Saved", "Guardado"]),
    (
        "unsaved",
        [
            "Alterações não salvas",
            "Unsaved changes",
            "Cambios sin guardar",
        ],
    ),
    (
        "invalid",
        [
            "Corrija o campo marcado",
            "Fix the marked field",
            "Corrige el campo marcado",
        ],
    ),
    (
        "needsModifier",
        [
            "Use ⌘, Ctrl ou Alt junto",
            "Add ⌘, Ctrl or Alt",
            "Añade ⌘, Ctrl o Alt",
        ],
    ),
    (
        "taken",
        [
            "Esse atalho já está em uso",
            "Shortcut already in use",
            "Ese atajo ya está en uso",
        ],
    ),
];

/// `language` is the `language` preference. Those people add themselves read in English.
pub fn text(key: &str, language: &str) -> &'static str {
    let at = match language {
        "pt_br" => 0,
        "es" => 2,
        _ => 1,
    };
    TEXTS
        .iter()
        .find(|(it, _)| *it == key)
        .map_or("", |(_, texts)| texts[at])
}
