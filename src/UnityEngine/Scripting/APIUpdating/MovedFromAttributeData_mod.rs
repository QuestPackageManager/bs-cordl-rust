use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+APIUpdating+MovedFromAttributeData")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting.APIUpdating", "MovedFromAttributeData", feature = "UnityEngine+Scripting+APIUpdating+MovedFromAttributeData")]
    struct MovedFromAttributeData {
        fields {
            pub className: __il::Gc<__il::Il2CppString>,
            pub nameSpace: __il::Gc<__il::Il2CppString>,
            pub assembly: __il::Gc<__il::Il2CppString>,
            pub classHasChanged: bool,
            pub nameSpaceHasChanged: bool,
            pub assemblyHasChanged: bool,
            pub autoUdpateAPI: bool,
        }
        methods {
            inst fn Set(autoUpdateAPI: bool, sourceNamespace: __il::Gc<__il::Il2CppString>, sourceAssembly: __il::Gc<__il::Il2CppString>, sourceClassName: __il::Gc<__il::Il2CppString>);
        }
    }
}
