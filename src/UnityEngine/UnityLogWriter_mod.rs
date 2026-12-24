use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UnityLogWriter")]
cordl_type! {
    #[il2cpp("UnityEngine", "UnityLogWriter", feature = "UnityEngine+UnityLogWriter")]
    class UnityLogWriter: crate::System::IO::TextWriter {
        methods {
            static fn Init();
            ctor fn New();
            static fn WriteStringToUnityLog(s: __il::Gc<__il::Il2CppString>);
            static fn WriteStringToUnityLogImpl(s: __il::Gc<__il::Il2CppString>);
            static fn WriteStringToUnityLogImpl_Injected(s: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(18) fn Write_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar0(value: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString1(s: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
