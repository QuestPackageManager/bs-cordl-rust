use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyName")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyName", feature = "UnityEngine+UIElements+StylePropertyName")]
    struct StylePropertyName {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StylePropertyName>,
        }
        fields {
            pub _id_k__BackingField: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId,
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyName+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::StylePropertyName_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StylePropertyName1(other: crate::UnityEngine::UIElements::StylePropertyName) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn StylePropertyIdFromString(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_StylePropertyId0(stylePropertyId: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) = ".ctor";
            inst fn get_id() -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StylePropertyName, rhs: crate::UnityEngine::UIElements::StylePropertyName) -> bool;
            static fn op_Implicit(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::StylePropertyName;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::StylePropertyName, rhs: crate::UnityEngine::UIElements::StylePropertyName) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyName+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyName/PropertyBag", feature = "UnityEngine+UIElements+StylePropertyName+PropertyBag")]
    class StylePropertyName_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::StylePropertyName> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyName+PropertyBag+IdProperty")]
            pub IdProperty = crate::UnityEngine::UIElements::StylePropertyName_PropertyBag_IdProperty;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyName+PropertyBag+NameProperty")]
            pub NameProperty = crate::UnityEngine::UIElements::StylePropertyName_PropertyBag_NameProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyName+PropertyBag+IdProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyName/PropertyBag/IdProperty", feature = "UnityEngine+UIElements+StylePropertyName+PropertyBag+IdProperty")]
    class StylePropertyName_PropertyBag_IdProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::StylePropertyName, crate::UnityEngine::UIElements::StyleSheets::StylePropertyId> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::StylePropertyName>) -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::StylePropertyName>, value: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyName+PropertyBag+NameProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyName/PropertyBag/NameProperty", feature = "UnityEngine+UIElements+StylePropertyName+PropertyBag+NameProperty")]
    class StylePropertyName_PropertyBag_NameProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::StylePropertyName, __il::Gc<__il::Il2CppString>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::StylePropertyName>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::StylePropertyName>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
