// Turns fixtures/samples.jsonl (stdin) into reference vectors (stdout) using the C++ node's own
// protocol library. Built only on the local viz-cpp-node branch test/rust-vectors; see README.md.
//
// Input, one object per line: {"kind", "name", "json"} or {"kind", "name", "hex"}.
// "hex" samples are unpacked instead of parsed: they carry bytes JSON cannot express.
#include <graphene/protocol/block.hpp>
#include <graphene/protocol/operations.hpp>

#include <fc/crypto/hex.hpp>
#include <fc/io/json.hpp>
#include <fc/utf8.hpp>

#include <iostream>

using namespace graphene::protocol;
using fc::flat_set;
using fc::mutable_variant_object;

std::string to_hex(const std::vector<char> &bytes) {
    return bytes.empty() ? std::string() : fc::to_hex(bytes.data(), bytes.size());
}

std::vector<char> from_hex(const std::string &hex) {
    std::vector<char> bytes(hex.size() / 2);
    if (!bytes.empty()) fc::from_hex(hex, bytes.data(), bytes.size());
    return bytes;
}

template<typename T>
T read(const fc::variant_object &in) {
    if (!in.contains("hex")) return in["json"].as<T>();
    T value;
    const auto bytes = from_hex(in["hex"].as_string());
    fc::datastream<const char *> ds(bytes.data(), bytes.size());
    fc::raw::unpack(ds, value);
    return value;
}

// Fields every kind has. "json" is left out when it is not printable as UTF-8 JSON.
template<typename T>
void common(mutable_variant_object &out, const T &value) {
    try {
        fc::variant json(value);
        if (fc::is_utf8(fc::json::to_string(json))) out("json", json);
    } catch (const fc::exception &) {
    }
    out("hex", to_hex(fc::raw::pack(value)));
}

void dump_operation(mutable_variant_object &out, const operation &op) {
    common(out, op);
    std::cerr << op.which() << "\n";
    try {
        operation_validate(op);
        out("valid", true);
    } catch (const fc::exception &e) {
        out("valid", false)("error", e.to_string().substr(0, 200));
        if (!fc::is_utf8(out["error"].as_string())) out.set("error", "(not utf8)");
    }
    flat_set<account_name_type> active, master, regular;
    std::vector<authority> other;
    operation_get_required_authorities(op, active, master, regular, other);
    out("active", active)("master", master)("regular", regular)("other", other);
}

void dump(mutable_variant_object &out, const std::string &kind, const fc::variant_object &in) {
    if (kind == "operation") {
        dump_operation(out, read<operation>(in));
    } else if (kind == "transaction") {
        auto trx = read<transaction>(in);
        common(out, trx);
        out("id", trx.id())("digest", trx.digest())("sig_digest", trx.sig_digest(CHAIN_ID));
    } else if (kind == "signed_transaction") {
        auto trx = read<signed_transaction>(in);
        common(out, trx);
        out("id", trx.id())("merkle_digest", trx.merkle_digest());
    } else if (kind == "signed_block_header") {
        auto header = read<signed_block_header>(in);
        common(out, header);
        out("id", header.id())("digest", header.digest());
    } else if (kind == "signed_block") {
        auto block = read<signed_block>(in);
        common(out, block);
        out("id", block.id())("merkle_root", block.calculate_merkle_root());
    } else if (kind == "header_extension") {
        common(out, read<block_header_extensions>(in));
    } else if (kind == "authority") {
        common(out, read<authority>(in));
    } else if (kind == "json_text") {
        const auto bytes = from_hex(in["hex"].as_string());
        const std::string text(bytes.begin(), bytes.end());
        bool valid = false;
        try { valid = fc::json::is_valid(text); } catch (const fc::exception &) {}
        out("hex", in["hex"])("valid", valid)("utf8", fc::is_utf8(text));
    } else if (kind == "asset_text") {
        out("text", in["text"]);
        try {
            auto value = asset::from_string(in["text"].as_string());
            out("hex", to_hex(fc::raw::pack(value)));
            out("printed", value.to_string());
        } catch (const fc::exception &) {
        }
    } else {
        FC_THROW("unknown kind ${k}", ("k", kind));
    }
}

int main() {
    std::string line;
    while (std::getline(std::cin, line)) {
        if (line.empty()) continue;
        try {
            const auto in = fc::json::from_string(line).get_object();
            const auto kind = in["kind"].as_string();
            mutable_variant_object out;
            out("kind", kind)("name", in["name"]);
            dump(out, kind, in);
            std::cout << fc::json::to_string(fc::variant(out), fc::json::stringify_large_ints_and_doubles) << "\n";
        } catch (const fc::exception &e) {
            std::cerr << "FAILED: " << line.substr(0, 200) << "\n" << e.to_detail_string() << "\n";
            return 1;
        }
    }
}
