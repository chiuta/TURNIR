# Securitate

## Cum raportezi o problemă

Scrie la **alexio@trom.tf**, cu pașii de reproducere. Te rog să nu deschizi o problemă publică înainte de un răspuns. Primești confirmarea în câteva zile.

## Ce trebuie să știi înainte de a-l folosi

- Serverul `turnir serve` **nu are HTTPS** și nici limitare de trafic. Este făcut pentru rețeaua locală a unui eveniment. Nu îl expune pe internet.
- Codul de arbitru (`--token`) și codurile personale ale participanților circulă în clar în acea rețea.
- Meciurile prin UDP (`duel host` / `duel join`) nu sunt criptate și nu autentifică adversarul.
- Implementările SHA-256, SHA-512 și Ed25519 sunt proprii, verificate pe vectorii de test publicați, dar **neauditate**.
- Fișierul cheii de semnare (`*.key`) nu se pune niciodată în depozit sau în arhive; `.gitignore` îl exclude.
- Boții WebAssembly rulează izolat (interpretor propriu cu buget de instrucțiuni în linia de comandă, Web Worker în pagină) și nu au acces la nimic din afara jocului.
