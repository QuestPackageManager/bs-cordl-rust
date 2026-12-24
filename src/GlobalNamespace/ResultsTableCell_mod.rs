use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResultsTableCell")]
cordl_type! {
    #[il2cpp("", "ResultsTableCell", feature = "ResultsTableCell")]
    class ResultsTableCell: crate::GlobalNamespace::TableCellWithSeparator, marker = UnityObject {
        fields {
            pub _border: __il::Gc<crate::UnityEngine::GameObject>,
            pub _orderText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _rankText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn SetData(order: i32, connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn _ctor() = ".ctor";
        }
    }
}
