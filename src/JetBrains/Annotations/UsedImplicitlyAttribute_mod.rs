use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+UsedImplicitlyAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "UsedImplicitlyAttribute", feature = "JetBrains+Annotations+UsedImplicitlyAttribute")]
    class UsedImplicitlyAttribute: crate::System::Attribute {
        fields {
            pub _UseKindFlags_k__BackingField: crate::JetBrains::Annotations::ImplicitUseKindFlags,
            pub _TargetFlags_k__BackingField: crate::JetBrains::Annotations::ImplicitUseTargetFlags,
        }
        methods {
            ctor fn New_0();
            ctor fn New_ImplicitUseKindFlags_ImplicitUseTargetFlags1(useKindFlags: crate::JetBrains::Annotations::ImplicitUseKindFlags, targetFlags: crate::JetBrains::Annotations::ImplicitUseTargetFlags);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ImplicitUseKindFlags_ImplicitUseTargetFlags1(useKindFlags: crate::JetBrains::Annotations::ImplicitUseKindFlags, targetFlags: crate::JetBrains::Annotations::ImplicitUseTargetFlags) = ".ctor";
        }
    }
}
