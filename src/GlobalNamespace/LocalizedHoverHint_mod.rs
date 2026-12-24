use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalizedHoverHint")]
cordl_type! {
    #[il2cpp("", "LocalizedHoverHint", feature = "LocalizedHoverHint")]
    class LocalizedHoverHint: crate::BGLib::Polyglot::LocalizedTextComponent_1<__il::Gc<crate::HMUI::HoverHint>>, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(5) fn SetText(hoverHint: __il::Gc<crate::HMUI::HoverHint>, value: __il::Gc<__il::Il2CppString>);
            virtual(6) fn UpdateAlignment(hoverHint: __il::Gc<crate::HMUI::HoverHint>, direction: crate::BGLib::Polyglot::LanguageDirection);
            inst fn _ctor() = ".ctor";
        }
    }
}
