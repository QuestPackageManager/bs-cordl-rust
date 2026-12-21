use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+EndPointListener")]
cordl_type! {
    #[il2cpp("System.Net", "EndPointListener", feature = "System+Net+EndPointListener")]
    class EndPointListener: __il::Il2CppObject {
        fields {
            pub listener: __il::Gc<crate::System::Net::HttpListener>,
            pub endpoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub sock: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub prefixes: __il::Gc<crate::System::Collections::Hashtable>,
            pub unhandled: __il::Gc<crate::System::Collections::ArrayList>,
            pub all: __il::Gc<crate::System::Collections::ArrayList>,
            pub cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
            pub secure: bool,
            pub unregistered: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Net::HttpConnection>, __il::Gc<crate::System::Net::HttpConnection>>>,
        }
        methods {
            static fn Accept(socket: __il::Gc<crate::System::Net::Sockets::Socket>, e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>, accepted: __il::ByRefMut<__il::Gc<crate::System::Net::Sockets::Socket>>);
            inst fn AddPrefix(prefix: __il::Gc<crate::System::Net::ListenerPrefix>, listener: __il::Gc<crate::System::Net::HttpListener>);
            inst fn AddSpecial(coll: __il::Gc<crate::System::Collections::ArrayList>, prefix: __il::Gc<crate::System::Net::ListenerPrefix>);
            inst fn BindContext(context: __il::Gc<crate::System::Net::HttpListenerContext>) -> bool;
            inst fn CheckIfRemove();
            inst fn Close();
            inst fn MatchFromList(host: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>, list: __il::Gc<crate::System::Collections::ArrayList>, prefix: __il::ByRefMut<__il::Gc<crate::System::Net::ListenerPrefix>>) -> __il::Gc<crate::System::Net::HttpListener>;
            ctor fn New(listener: __il::Gc<crate::System::Net::HttpListener>, addr: __il::Gc<crate::System::Net::IPAddress>, port: i32, secure: bool);
            static fn OnAccept(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>);
            static fn ProcessAccept(args: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>);
            inst fn RemoveConnection(conn: __il::Gc<crate::System::Net::HttpConnection>);
            inst fn RemovePrefix(prefix: __il::Gc<crate::System::Net::ListenerPrefix>, listener: __il::Gc<crate::System::Net::HttpListener>);
            inst fn RemoveSpecial(coll: __il::Gc<crate::System::Collections::ArrayList>, prefix: __il::Gc<crate::System::Net::ListenerPrefix>) -> bool;
            inst fn SearchListener(uri: __il::Gc<crate::System::Uri>, prefix: __il::ByRefMut<__il::Gc<crate::System::Net::ListenerPrefix>>) -> __il::Gc<crate::System::Net::HttpListener>;
            inst fn UnbindContext(context: __il::Gc<crate::System::Net::HttpListenerContext>);
            inst fn _ctor(listener: __il::Gc<crate::System::Net::HttpListener>, addr: __il::Gc<crate::System::Net::IPAddress>, port: i32, secure: bool) = ".ctor";
            inst fn get_Listener() -> __il::Gc<crate::System::Net::HttpListener>;
        }
    }
}
