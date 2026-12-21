use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelMissionParser")]
cordl_type! {
    #[il2cpp("", "LevelMissionParser", feature = "LevelMissionParser")]
    class LevelMissionParser: __il::Il2CppObject {
        fields {
            pub _functions: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::LevelMissionParser_ParserFunction>>>,
        }
        types {
            #[cfg(feature = "LevelMissionParser+ParserFunction")]
            pub ParserFunction = crate::GlobalNamespace::LevelMissionParser_ParserFunction;
        }
        methods {
            inst fn AddFunction(name: __il::Gc<__il::Il2CppString>, function: __il::Gc<crate::GlobalNamespace::LevelMissionParser_ParserFunction>);
            ctor fn New();
            inst fn ParseFunction(s: __il::Gc<__il::Il2CppString>, start: i32, length: i32) -> bool;
            inst fn Parse_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> bool = "Parse";
            inst fn Parse_i32_i32_1(s: __il::Gc<__il::Il2CppString>, start: i32, length: i32) -> bool = "Parse";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LevelMissionParser+ParserFunction")]
cordl_type! {
    #[il2cpp("", "LevelMissionParser/ParserFunction", feature = "LevelMissionParser+ParserFunction")]
    class LevelMissionParser_ParserFunction: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(functionParams: __il::Gc<__il::Il2CppArray<f32>>, paramCount: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(functionParams: __il::Gc<__il::Il2CppArray<f32>>, paramCount: i32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
