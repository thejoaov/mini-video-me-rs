//! Languages: the built-in ones and those people add to their preferences.

use serde_json::{Map, Value, json};

use crate::js;

fn language(id: &str, display_name: &str, terms: &[(&str, &str)]) -> Value {
    let dictionary: Map<String, Value> = terms
        .iter()
        .map(|(key, term)| ((*key).to_owned(), Value::from(*term)))
        .collect();

    json!({ "id": id, "displayName": display_name, "dictionary": dictionary })
}

fn built_in() -> Vec<Value> {
    vec![
        language(
            "pt_br",
            "Português (Brasil)",
            &[
                ("default", "Padrão"),
                ("language", "Idiomas"),
                ("topLeft", "Superior Esquerda"),
                ("topRight", "Superior Direita"),
                ("bottomLeft", "Inferior Esquerda"),
                ("bottomRight", "Inferior Direita"),
                ("small", "Pequena"),
                ("large", "Grande"),
                ("settings", "Preferências"),
                ("resetSettings", "Resetar Preferências"),
                (
                    "resetSettingsConfirmation",
                    "Você tem certeza que deseja resetar as preferências?",
                ),
                ("themes", "Temas"),
                ("windowSize", "Tamanhos da Janela"),
                ("screenEdge", "Extremidades da Tela"),
                ("display", "Tela"),
                ("displays", "Telas"),
                ("videoInputSource", "Fontes de Vídeo"),
                ("close", "Fechar"),
                ("loading", "Carregando a câmera"),
                ("connected", "Conectando a câmera"),
                ("disconnected", "Câmera desconectada"),
                ("notFound", "Câmera não encontrada"),
                ("yes", "Sim"),
                ("no", "Não"),
            ],
        ),
        language(
            "default",
            "English",
            &[
                ("default", "Default"),
                ("language", "Languages"),
                ("topLeft", "Top Left"),
                ("topRight", "Top Right"),
                ("bottomLeft", "Bottom Left"),
                ("bottomRight", "Bottom Right"),
                ("small", "Small"),
                ("large", "Large"),
                ("settings", "Settings"),
                ("resetSettings", "Reset Settings"),
                (
                    "resetSettingsConfirmation",
                    "Are you sure you want to reset the settings?",
                ),
                ("themes", "Themes"),
                ("windowSize", "Window Sizes"),
                ("screenEdge", "Screen Edges"),
                ("display", "Display"),
                ("displays", "Displays"),
                ("videoInputSource", "Video Input Sources"),
                ("close", "Close"),
                ("loading", "Camera loading"),
                ("connected", "Camera connected"),
                ("disconnected", "Camera disconnected"),
                ("notFound", "Camera not found"),
                ("yes", "Yes"),
                ("no", "No"),
            ],
        ),
        language(
            "es",
            "Español",
            &[
                ("default", "Estándar"),
                ("language", "Idiomas"),
                ("topLeft", "Arriba Izquierda"),
                ("topRight", "Arriba Derecha"),
                ("bottomLeft", "Inferior Izquierda"),
                ("bottomRight", "Inferior Derecha"),
                ("small", "Pequeña"),
                ("large", "Grande"),
                ("settings", "Preferencias"),
                ("resetSettings", "Reiniciar Preferencias"),
                (
                    "resetSettingsConfirmation",
                    "¿Estás seguro de que quieres reiniciar las preferencias?",
                ),
                ("themes", "Temas"),
                ("windowSize", "Tamaños de Ventanas"),
                ("screenEdge", "Bordes de la Pantalla"),
                ("display", "Pantalla"),
                ("displays", "Pantallas"),
                ("videoInputSource", "Fuentes de Vídeo"),
                ("close", "Cerrar"),
                ("loading", "Cargando la cámara"),
                ("connected", "Conectar la cámara"),
                ("disconnected", "Cámara desconectada"),
                ("notFound", "Cámara no encontrada"),
                ("yes", "Sí"),
                ("no", "No"),
            ],
        ),
    ]
}

/// Every language available, in menu order.
#[derive(Clone, Debug)]
pub struct Languages(Vec<Value>);

impl Languages {
    /// `custom` is the `customLanguages` preference.
    pub fn new(custom: Option<&Value>) -> Self {
        let custom = custom
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .cloned();

        Self(built_in().into_iter().chain(custom).collect())
    }

    /// The id and display name of each language.
    pub fn iter(&self) -> impl Iterator<Item = (&Value, String)> {
        self.0
            .iter()
            .map(|it| (&it["id"], js::label(&it["displayName"])))
    }

    /// A term in the given language, or in English when that language does not have it.
    pub fn term(&self, key: &str, language: &str) -> String {
        let find = |id: &str| self.0.iter().find(|it| it["id"] == id);

        [find(language), find("default")]
            .into_iter()
            .flatten()
            .map(|it| &it["dictionary"][key])
            .find(|term| js::truthy(term))
            .map(js::string)
            .unwrap_or_default()
    }
}
