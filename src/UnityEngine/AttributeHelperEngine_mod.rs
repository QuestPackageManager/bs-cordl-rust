use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AttributeHelperEngine")]
cordl_type! {
    #[il2cpp("UnityEngine", "AttributeHelperEngine", feature = "UnityEngine+AttributeHelperEngine")]
    class AttributeHelperEngine: __il::Il2CppObject {
        methods {
            static fn CheckIsEditorScript(klass: __il::Gc<crate::System::Type>) -> i32;
            static fn GetCustomAttributeOfType<T>(klass: __il::Gc<crate::System::Type>) -> T;
            static fn GetDefaultExecutionOrderFor(klass: __il::Gc<crate::System::Type>) -> i32;
            static fn GetExecuteMode(klass: __il::Gc<crate::System::Type>) -> i32;
            static fn GetParentTypeDisallowingMultipleInclusion(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetRequiredComponents(klass: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
        }
    }
}
