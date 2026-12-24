use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+AlphabetScrollbar")]
cordl_type! {
    #[il2cpp("HMUI", "AlphabetScrollbar", feature = "HMUI+AlphabetScrollbar")]
    class AlphabetScrollbar: crate::HMUI::Interactable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _characterHeight: f32,
            pub _normalColor: crate::UnityEngine::Color,
            pub _textPrefab: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _prealocatedTexts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
            pub _highlightImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _characterScrollData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::AlphabetScrollInfo_Data>>>,
            pub _texts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
            pub _highlightedCharacterIndex: i32,
            pub _pointerIsDown: bool,
        }
        methods {
            virtual(4) fn Awake();
            inst fn GetPointerCharacterIndex(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> i32;
            inst fn InitText(text: __il::Gc<crate::TMPro::TextMeshProUGUI>, character: __il::Il2CppChar);
            ctor fn New();
            inst fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn PointerMoveInsideCoroutine(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn PrepareTransforms();
            inst fn RefreshHighlight();
            inst fn SetData(characterScrollData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::AlphabetScrollInfo_Data>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
