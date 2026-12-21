use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeNameParser")]
cordl_type! {
    #[il2cpp("System", "TypeNameParser", feature = "System+TypeNameParser")]
    class TypeNameParser: __il::Il2CppObject {
        methods {
            static fn GetType(typeName: __il::Gc<__il::Il2CppString>, assemblyResolver: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Reflection::AssemblyName>, __il::Gc<crate::System::Reflection::Assembly>>>, typeResolver: __il::Gc<crate::System::Func_4<__il::Gc<crate::System::Reflection::Assembly>, __il::Gc<__il::Il2CppString>, bool, __il::Gc<crate::System::Type>>>, throwOnError: bool, ignoreCase: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Type>;
        }
    }
}
