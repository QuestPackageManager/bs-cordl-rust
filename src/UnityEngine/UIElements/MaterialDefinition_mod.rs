use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MaterialDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MaterialDefinition", feature = "UnityEngine+UIElements+MaterialDefinition")]
    struct MaterialDefinition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::MaterialDefinition>,
        }
        fields {
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub propertyValues: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::MaterialPropertyValue>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+MaterialDefinition+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::MaterialDefinition_PropertyBag;
        }
        methods {
            inst fn BuildPropertyBlock() -> __il::Gc<crate::UnityEngine::MaterialPropertyBlock>;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_MaterialDefinition0(other: crate::UnityEngine::UIElements::MaterialDefinition) -> bool = "Equals";
            static fn FromMaterial(m: __il::Gc<crate::UnityEngine::Material>) -> crate::UnityEngine::UIElements::MaterialDefinition;
            static fn FromObject(obj: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::UIElements::MaterialDefinition;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(other: crate::UnityEngine::UIElements::MaterialDefinition) = ".ctor";
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::MaterialDefinition, rhs: crate::UnityEngine::UIElements::MaterialDefinition) -> bool;
            static fn op_Implicit(m: __il::Gc<crate::UnityEngine::Material>) -> crate::UnityEngine::UIElements::MaterialDefinition;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::MaterialDefinition, rhs: crate::UnityEngine::UIElements::MaterialDefinition) -> bool;
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MaterialDefinition+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MaterialDefinition/PropertyBag", feature = "UnityEngine+UIElements+MaterialDefinition+PropertyBag")]
    class MaterialDefinition_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::MaterialDefinition> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+MaterialDefinition+PropertyBag+MaterialProperty")]
            pub MaterialProperty = crate::UnityEngine::UIElements::MaterialDefinition_PropertyBag_MaterialProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+MaterialDefinition+PropertyBag+MaterialProperty"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MaterialDefinition/PropertyBag/MaterialProperty", feature = "UnityEngine+UIElements+MaterialDefinition+PropertyBag+MaterialProperty")]
    class MaterialDefinition_PropertyBag_MaterialProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::MaterialDefinition, __il::Gc<crate::UnityEngine::Material>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>) -> __il::Gc<crate::UnityEngine::Material>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>, value: __il::Gc<crate::UnityEngine::Material>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
