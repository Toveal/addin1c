#include <string>
#include <vector>

#include "ComponentBase.h"
#include "AddInDefBase.h"

// Fake platform connection (IAddInDefBaseEx): records messages from AddError.
struct TestMessage
{
    unsigned short wcode;
    std::u16string source;
    std::u16string descr;
    long scode;
};

static std::u16string to_u16(const WCHAR_T *s)
{
    return s ? std::u16string(s) : std::u16string();
}

class TestConnection : public IAddInDefBaseEx
{
public:
    std::vector<TestMessage> messages;

    bool ADDIN_API AddError(unsigned short wcode, const WCHAR_T *source,
                            const WCHAR_T *descr, long scode) override
    {
        messages.push_back(TestMessage{wcode, to_u16(source), to_u16(descr), scode});
        return true;
    }
    bool ADDIN_API Read(WCHAR_T *, tVariant *, long *, WCHAR_T **) override { return false; }
    bool ADDIN_API Write(WCHAR_T *, tVariant *) override { return false; }
    bool ADDIN_API RegisterProfileAs(WCHAR_T *) override { return false; }
    bool ADDIN_API SetEventBufferDepth(long lDepth) override
    {
        depth = lDepth;
        return true;
    }
    long ADDIN_API GetEventBufferDepth() override { return depth; }
    bool ADDIN_API ExternalEvent(WCHAR_T *, WCHAR_T *, WCHAR_T *) override { return true; }
    void ADDIN_API CleanEventBuffer() override {}
    bool ADDIN_API SetStatusLine(WCHAR_T *) override { return true; }
    void ADDIN_API ResetStatusLine() override {}
    IInterface *ADDIN_API GetInterface(Interfaces) override { return nullptr; }

private:
    long depth = 1;
};

extern "C" void *CreateConnection()
{
    return static_cast<IAddInDefBase *>(new TestConnection());
}

extern "C" void DeleteConnection(void *conn)
{
    delete static_cast<TestConnection *>(static_cast<IAddInDefBase *>(conn));
}

static TestConnection *from_ptr(void *conn)
{
    return static_cast<TestConnection *>(static_cast<IAddInDefBase *>(conn));
}

extern "C" void ConnectionClearMessages(void *conn)
{
    from_ptr(conn)->messages.clear();
}

extern "C" long ConnectionMessageCount(void *conn)
{
    return static_cast<long>(from_ptr(conn)->messages.size());
}

extern "C" bool ConnectionGetMessage(void *conn, long index, unsigned short *wcode,
                                     const char16_t **source, const char16_t **descr, long *scode)
{
    auto &messages = from_ptr(conn)->messages;
    if (index < 0 || static_cast<size_t>(index) >= messages.size())
        return false;
    auto &m = messages[index];
    *wcode = m.wcode;
    *source = m.source.c_str();
    *descr = m.descr.c_str();
    *scode = m.scode;
    return true;
}
