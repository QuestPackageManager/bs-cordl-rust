use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+SupportedOnRendererAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "SupportedOnRendererAttribute", feature = "UnityEngine+Rendering+Universal+SupportedOnRendererAttribute")]
    class SupportedOnRendererAttribute: crate::System::Attribute {
        fields {
            pub _rendererTypes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New_Il2CppArray1(renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            ctor fn New_Type0(renderer: __il::Gc<crate::System::Type>);
            inst fn _ctor_Il2CppArray1(renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn _ctor_Type0(renderer: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_rendererTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
        }
    }
}
