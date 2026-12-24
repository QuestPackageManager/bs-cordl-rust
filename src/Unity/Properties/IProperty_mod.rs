use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IProperty", feature = "Unity+Properties+IProperty")]
    interface IProperty, contract = IProperty_Methods {
        methods {
            virtual(1) fn DeclaredValueType() -> __il::Gc<crate::System::Type>;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
