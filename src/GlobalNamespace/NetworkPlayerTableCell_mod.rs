use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPlayerTableCell")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerTableCell", feature = "NetworkPlayerTableCell")]
    class NetworkPlayerTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _playerNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _separator: __il::Gc<crate::UnityEngine::GameObject>,
            pub _privateIcon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _spectateIcon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _partyLeaderIcon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _bgImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _highlightImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _textColorNormal: crate::UnityEngine::Color,
            pub _textColorMe: crate::UnityEngine::Color,
            pub _textColorSelected: crate::UnityEngine::Color,
            pub _isMe: bool,
        }
        methods {
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            ctor fn New();
            inst fn RefreshVisuals();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn SetData(userName: __il::Gc<__il::Il2CppString>, isOpenParty: bool, wantsToPlayNextLevel: bool, isMyPartyOwner: bool, isMe: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_activeColor() -> crate::UnityEngine::Color;
            inst fn get_showSeparator() -> bool;
            inst fn set_showSeparator(value: bool);
        }
    }
}
