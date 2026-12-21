use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Versioning+TargetFrameworkAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Versioning", "TargetFrameworkAttribute", feature = "System+Runtime+Versioning+TargetFrameworkAttribute")]
    class TargetFrameworkAttribute: crate::System::Attribute {
        fields {
            pub _frameworkName: __il::Gc<__il::Il2CppString>,
            pub _frameworkDisplayName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(frameworkName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(frameworkName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_FrameworkDisplayName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
