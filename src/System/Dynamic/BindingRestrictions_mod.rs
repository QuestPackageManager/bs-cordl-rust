use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions", feature = "System+Dynamic+BindingRestrictions")]
    class BindingRestrictions: __il::Il2CppObject, contract = BindingRestrictions_Methods {
        types {
            #[cfg(feature = "System+Dynamic+BindingRestrictions+BindingRestrictionsProxy")]
            pub BindingRestrictionsProxy = crate::System::Dynamic::BindingRestrictions_BindingRestrictionsProxy;
            #[cfg(feature = "System+Dynamic+BindingRestrictions+CustomRestriction")]
            pub CustomRestriction = crate::System::Dynamic::BindingRestrictions_CustomRestriction;
            #[cfg(feature = "System+Dynamic+BindingRestrictions+InstanceRestriction")]
            pub InstanceRestriction = crate::System::Dynamic::BindingRestrictions_InstanceRestriction;
            #[cfg(feature = "System+Dynamic+BindingRestrictions+MergedRestriction")]
            pub MergedRestriction = crate::System::Dynamic::BindingRestrictions_MergedRestriction;
            #[cfg(feature = "System+Dynamic+BindingRestrictions+TestBuilder")]
            pub TestBuilder = crate::System::Dynamic::BindingRestrictions_TestBuilder;
            #[cfg(feature = "System+Dynamic+BindingRestrictions+TypeRestriction")]
            pub TypeRestriction = crate::System::Dynamic::BindingRestrictions_TypeRestriction;
        }
        methods {
            abstract(4) fn GetExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn GetInstanceRestriction(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Dynamic::BindingRestrictions>;
            static fn GetTypeRestriction_DynamicMetaObject1(obj: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::BindingRestrictions> = "GetTypeRestriction";
            static fn GetTypeRestriction_Expression_Type0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Dynamic::BindingRestrictions> = "GetTypeRestriction";
            inst fn Merge(restrictions: __il::Gc<crate::System::Dynamic::BindingRestrictions>) -> __il::Gc<crate::System::Dynamic::BindingRestrictions>;
            ctor fn New();
            inst fn ToExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+BindingRestrictionsProxy")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/BindingRestrictionsProxy", feature = "System+Dynamic+BindingRestrictions+BindingRestrictionsProxy")]
    class BindingRestrictions_BindingRestrictionsProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+TestBuilder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/TestBuilder", feature = "System+Dynamic+BindingRestrictions+TestBuilder")]
    class BindingRestrictions_TestBuilder: __il::Il2CppObject {
        fields {
            pub _unique: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Dynamic::BindingRestrictions>>>,
            pub _tests: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::System::Dynamic::BindingRestrictions_TestBuilder_AndNode>>,
        }
        types {
            #[cfg(feature = "System+Dynamic+BindingRestrictions+TestBuilder+AndNode")]
            pub AndNode = crate::System::Dynamic::BindingRestrictions_TestBuilder_AndNode;
        }
        methods {
            inst fn Append(restrictions: __il::Gc<crate::System::Dynamic::BindingRestrictions>);
            ctor fn New();
            inst fn Push(node: __il::Gc<crate::System::Linq::Expressions::Expression>, depth: i32);
            inst fn ToExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+TestBuilder+AndNode")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/TestBuilder/AndNode", feature = "System+Dynamic+BindingRestrictions+TestBuilder+AndNode")]
    struct BindingRestrictions_TestBuilder_AndNode {
        fields {
            pub Depth: i32,
            pub Node: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
    }
}
