use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizedTextMeshPro")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizedTextMeshPro", feature = "BGLib+Polyglot+LocalizedTextMeshPro")]
    class LocalizedTextMeshPro: crate::BGLib::Polyglot::LocalizedTextComponent_1<__il::Gc<crate::TMPro::TextMeshPro>>, marker = UnityObject {
        methods {
            static fn IsAlignmentLeft(alignment: crate::TMPro::TextAlignmentOptions) -> bool;
            static fn IsAlignmentRight(alignment: crate::TMPro::TextAlignmentOptions) -> bool;
            static fn IsOppositeDirection(alignment: crate::TMPro::TextAlignmentOptions, direction: crate::BGLib::Polyglot::LanguageDirection) -> bool;
            ctor fn New();
            virtual(5) fn SetText(text: __il::Gc<crate::TMPro::TextMeshPro>, value: __il::Gc<__il::Il2CppString>);
            virtual(6) fn UpdateAlignment(text: __il::Gc<crate::TMPro::TextMeshPro>, direction: crate::BGLib::Polyglot::LanguageDirection);
            inst fn _ctor() = ".ctor";
        }
    }
}
