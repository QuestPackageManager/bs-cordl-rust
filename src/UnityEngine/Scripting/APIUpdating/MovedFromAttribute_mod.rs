use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+APIUpdating+MovedFromAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting.APIUpdating", "MovedFromAttribute", feature = "UnityEngine+Scripting+APIUpdating+MovedFromAttribute")]
    class MovedFromAttribute: crate::System::Attribute {
        fields {
            pub data: crate::UnityEngine::Scripting::APIUpdating::MovedFromAttributeData,
        }
        methods {
            ctor fn New_Il2CppString1(sourceNamespace: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_Il2CppString_Il2CppString_Il2CppString0(autoUpdateAPI: bool, sourceNamespace: __il::Gc<__il::Il2CppString>, sourceAssembly: __il::Gc<__il::Il2CppString>, sourceClassName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString1(sourceNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppString_Il2CppString_Il2CppString0(autoUpdateAPI: bool, sourceNamespace: __il::Gc<__il::Il2CppString>, sourceAssembly: __il::Gc<__il::Il2CppString>, sourceClassName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
