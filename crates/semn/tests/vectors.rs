use semn::*;

fn bytes(h: &str) -> Vec<u8> {
    (0..h.len() / 2)
        .map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).unwrap())
        .collect()
}

#[test]
fn sha512_standard_vectors() {
    assert_eq!(hex(&sha512(b"abc")), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    assert_eq!(hex(&sha512(b"")), "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e");
    assert_eq!(hex(&sha512(&[b'a'; 1000])), "67ba5535a46e3f86dbfbed8cbbaf0125c76ed549ff8b0b9e03e0c88cf90fa634fa7b12b47d77b694de488ace8d9a65967dc96df599727d3292a8d9d447709c97");
}

#[test]
fn rfc8032_test_1() {
    let seed: [u8; 32] =
        unhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60").unwrap();
    assert_eq!(
        hex(&public_key(&seed)),
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
    );
    assert_eq!(
        hex(&sign(&seed, b"")),
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
    );
}

/// Vectori produși cu o implementare independentă (biblioteca Python „cryptography”).
#[test]
fn matches_independent_implementation() {
    for (seed, public, msg, sig) in [
        ("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f", "03a107bff3ce10be1d70dd18e74bc09967e4d6309ba50d5f1ddc8664125531b8", "5455524e4952", "0e156bb751ad194a5a5722c74158f0f821fc1a5c2ac69f446151d525b1039447865e801b5e6152409552f0572b07fc38b1f70f455b3e4057e1956550760d110c"),
        ("2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881", "cd977bb6a45ae50a6c379f21dfbb27f295bd79b7e6dd5bbb18651a2ae004db88", "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7", "9b24177b7499335e5083cb68a142c727f6017d593ad2eb30c0280c127f5970f3d96669bf2ce5ace401c90b30b983272e8d322d8fb0e3d5479c98d83b896d8f0d"),
        ("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "76a1592044a6e4f511265bca73a604d90b0529d1df602be30a19a9257660d1f5", "", "ee00ac6e44a6a43bc3a701c137b467473e32a4bed47d3293fe6186fe9868c7d254024f65ffa552487bdbd34aaccd1e82c1a20a191d183dbb64c3523cccd89c0f"),
    ] {
        let seed: [u8; 32] = unhex(seed).unwrap();
        let public: [u8; 32] = unhex(public).unwrap();
        let (msg, want) = (bytes(msg), bytes(sig));
        assert_eq!(public_key(&seed), public);
        let got = sign(&seed, &msg);
        assert_eq!(got.to_vec(), want);
        assert!(verify(&public, &msg, &got));
        // Orice modificare este respinsă: mesaj, semnătură, cheie.
        let mut m2 = msg.clone();
        m2.push(1);
        assert!(!verify(&public, &m2, &got));
        for i in [0usize, 31, 32, 63] {
            let mut s2 = got;
            s2[i] ^= 1;
            assert!(!verify(&public, &msg, &s2));
        }
        let mut p2 = public;
        p2[3] ^= 4;
        assert!(!verify(&p2, &msg, &got));
    }
}

#[test]
fn hex_helpers() {
    assert_eq!(unhex::<2>("0aff"), Some([10, 255]));
    assert_eq!(unhex::<2>("0af"), None);
    assert_eq!(unhex::<2>("zzzz"), None);
}
