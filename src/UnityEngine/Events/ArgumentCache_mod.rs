use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+ArgumentCache")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "ArgumentCache", feature = "UnityEngine+Events+ArgumentCache")]
    class ArgumentCache: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_ObjectArgument: __il::Gc<crate::UnityEngine::Object>,
            pub m_ObjectArgumentAssemblyTypeName: __il::Gc<__il::Il2CppString>,
            pub m_IntArgument: i32,
            pub m_FloatArgument: f32,
            pub m_StringArgument: __il::Gc<__il::Il2CppString>,
            pub m_BoolArgument: bool,
        }
        methods {
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn _ctor() = ".ctor";
            inst fn get_boolArgument() -> bool;
            inst fn get_floatArgument() -> f32;
            inst fn get_intArgument() -> i32;
            inst fn get_stringArgument() -> __il::Gc<__il::Il2CppString>;
            inst fn get_unityObjectArgument() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_unityObjectArgumentAssemblyTypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
