use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ManifestResourceInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "ManifestResourceInfo", feature = "System+Reflection+ManifestResourceInfo")]
    class ManifestResourceInfo: __il::Il2CppObject {
        fields {
            pub _ReferencedAssembly_k__BackingField: __il::Gc<crate::System::Reflection::Assembly>,
            pub _FileName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ResourceLocation_k__BackingField: crate::System::Reflection::ResourceLocation,
        }
        methods {
            ctor fn New(containingAssembly: __il::Gc<crate::System::Reflection::Assembly>, containingFileName: __il::Gc<__il::Il2CppString>, resourceLocation: crate::System::Reflection::ResourceLocation);
            inst fn _ctor(containingAssembly: __il::Gc<crate::System::Reflection::Assembly>, containingFileName: __il::Gc<__il::Il2CppString>, resourceLocation: crate::System::Reflection::ResourceLocation) = ".ctor";
            virtual(5) fn get_FileName() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_ReferencedAssembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(6) fn get_ResourceLocation() -> crate::System::Reflection::ResourceLocation;
        }
    }
}
