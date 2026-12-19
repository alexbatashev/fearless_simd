"""Tripwires for proof review. Each verifier still checks its own obligations."""
from hashlib import sha256
from pathlib import Path
import re


def require(condition, reason):
    if not condition:
        raise SystemExit(f"proof audit failed: {reason}")


# Changes to trusted models or quantified Kani inputs must be explicitly
# reviewed. Keep implementation and arbitrary-length proof bodies unpinned.
reviewed = {
    "../support/hax/GraphlogCheck.lean": "c7caff68c1882805bd9f7f93ec1bd169f41b2882a4437c169ff8056f8e821259",
    "../support/hax/Width.lean": "489f0add3107f67bbec033deb91b1f94e24ad078170f1d9b311fb582ec2c42a4",
    "../cargo-fearless-simd/src/lifted.rs": "74b4adbc46fb7cf8324802f240c27398dd00cfc7ba7af11219641e6d39c9dfb3",
    "../cargo-fearless-simd/src/conversions.rs": "f26e860d9b1eda3decdf0121d389301e77d8c3abc2888de05af0ba8c50e01971",
    "../cargo-fearless-simd/src/floats.rs": "b5bbae729e04ace003c94e84081e3611b3cb34e86e8d987f70d5f8787df57177",
    "../cargo-fearless-simd/src/imports.rs": "d01a4ca0a29b36151275f62c428bb125accbae03e1f258532777743f81d25ac9",
    "../cargo-fearless-simd/src/main.rs": "44d82cd35d450e32a7e567252baadc75d767d70e4d5a9033667f2777c5ba9a1c",
    "../cargo-fearless-simd/src/semantics.rs": "afed53f56e916be1fa06466d4e074fc1db564f7bda14392cd15f9f3d15cb9d2a",
    "../cargo-fearless-simd/tests/downstream.rs": "63642a6d5d77aeff5de783e14d14937b70efe2784439840bad6ecb93538efe7c",
    "../support/hax/Cargo.toml": "17ecab5ac7c340a78d8178454c35fd302a52b181cd4a4d44cf72afc8d8caefcd",
    "../support/verus/lib.rs": "901355b85bac4df1b3128114c4a01364574324fe2daa5d9763573e7e0ba8fdbb",
    "../support/verus/Cargo.toml": "f70aa5907fe9ad1e8dd6a9b8d98d88c4545f71e3a8c439f2d413562881da4588",
    "../support/hax/Domains.lean": "def95cfc01635739a2b26232acfd399ba70f05ac7484898e8b876b2c64b239a0",
    "../support/hax/client.rs": "f5ce3de99539fb920b751645cdaf81c02b739558cfeea368b5e8388f66aed382",
    "../support/hax/Proofs.lean": "2977c4133b83688d44d00003195c6c64b1fba7e61373afc5524b7aaa869e9dd0",
    "../support/hax/Float.lean.in": "11425f1c72071a29ac87f0b54210716409bb4905dd88f96dc3cb283726276304",
    "../support/hax/Conversions.lean.in": "407ef588c934c959ebf66d83235fe1214b64c9de339bc6f79d61eab86197f10f",
    "../support/verus/annotate.py": "3627271f5db56cab0fd20ca6bef4fb11f64d08b9cef401c013a0569f78c8250e",
    "../support/verus/primitives.rs": "53f1c4ee9a07ddfb6b75df94075374bd2443dcc627619c3b152ee15d7d29ee27",
    "../support/hax/model.rs": "cb490825fcd92086553d4ef5dacd32bcd2f9be93beef401ebf95918dbb612dbf",
    "../support/hax/Primitives.lean": "984aa30e52ae67f5582ee69d8ba3e730943501ffec7bdb0b95b0e1062d9c467a",
    "src/proofs.rs": "1df4b1e40e76cd941d0a7b4af35815ec14ccb5dca702c00b2637afcacfb67973",
    "lean/Check.lean": "67afcfbf6fb2544817967b928a4e67f925102fa6eeae27ca03f9f7e95c696216",
    "verus/client.rs": "ab15b9ab39f3b95bb62be8ba846ade14d3e85fe4ddf2323f76c3963b786c8995",
}
for path, digest in reviewed.items():
    require(sha256(Path(path).read_bytes()).hexdigest() == digest,
            f"review required for changed proof boundary in {path}")

approved = {
    "src/proofs.rs": ["unsafe { Sse2::assume_supported() }", "kani::assume(len <= input.len());"],
}
marker = re.compile(
    r"\b(axiom|sorry|sorryAx|admit|assume\w*|external\w*|stub\w*|"
    r"exec_allows_no_decreases_clause|verifier|trusted|unsafe)\b"
)
for directory in ("src", "lean", "verus"):
    for path in Path(directory).rglob("*"):
        if path.suffix not in (".rs", ".lean"):
            continue
        text = path.read_text()
        lines = (line.strip() for line in text.splitlines())
        actual = [line for line in lines if not line.startswith(("//", "--")) and marker.search(line)]
        require(actual == approved.get(str(path), []),
                f"unapproved trust marker or changed assumptions in {path}: {actual}")
