use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValuePropertyBag_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValuePropertyBag`2", feature = "UnityEngine+UIElements+StyleValuePropertyBag_2")]
    class StyleValuePropertyBag_2<TContainer, TValue>: crate::Unity::Properties::ContainerPropertyBag_1<TContainer> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleValuePropertyBag_2+KeywordProperty")]
            pub KeywordProperty = crate::UnityEngine::UIElements::StyleValuePropertyBag_2_KeywordProperty<TContainer, TValue>;
            #[cfg(feature = "UnityEngine+UIElements+StyleValuePropertyBag_2+ValueProperty")]
            pub ValueProperty = crate::UnityEngine::UIElements::StyleValuePropertyBag_2_ValueProperty<TContainer, TValue>;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValuePropertyBag_2+KeywordProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValuePropertyBag`2/KeywordProperty", feature = "UnityEngine+UIElements+StyleValuePropertyBag_2+KeywordProperty")]
    class StyleValuePropertyBag_2_KeywordProperty<TContainer, TValue>: crate::Unity::Properties::Property_2<TContainer, crate::UnityEngine::UIElements::StyleKeyword> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TContainer>) -> crate::UnityEngine::UIElements::StyleKeyword;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<TContainer>, value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValuePropertyBag_2+ValueProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValuePropertyBag`2/ValueProperty", feature = "UnityEngine+UIElements+StyleValuePropertyBag_2+ValueProperty")]
    class StyleValuePropertyBag_2_ValueProperty<TContainer, TValue>: crate::Unity::Properties::Property_2<TContainer, TValue> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TContainer>) -> TValue;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<TContainer>, value: TValue);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
