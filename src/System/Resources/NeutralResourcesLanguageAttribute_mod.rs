use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+NeutralResourcesLanguageAttribute")]
cordl_type! {
    #[il2cpp("System.Resources", "NeutralResourcesLanguageAttribute", feature = "System+Resources+NeutralResourcesLanguageAttribute")]
    class NeutralResourcesLanguageAttribute: crate::System::Attribute {
        fields {
            pub _CultureName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Location_k__BackingField: crate::System::Resources::UltimateResourceFallbackLocation,
        }
        methods {
            ctor fn New(cultureName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(cultureName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CultureName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Location() -> crate::System::Resources::UltimateResourceFallbackLocation;
        }
    }
}
