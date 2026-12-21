use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+InternalsVisibleToAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "InternalsVisibleToAttribute", feature = "System+Runtime+CompilerServices+InternalsVisibleToAttribute")]
    class InternalsVisibleToAttribute: crate::System::Attribute {
        fields {
            pub _assemblyName: __il::Gc<__il::Il2CppString>,
            pub _allInternalsVisible: bool,
        }
        methods {
            ctor fn New(assemblyName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(assemblyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_AllInternalsVisible(value: bool);
        }
    }
}
