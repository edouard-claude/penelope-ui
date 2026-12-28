# Politique commune aux trois points d'entrée macOS.
mode=${PENELOPE_MAC_MODE:-development}
identity=${PENELOPE_MAC_SIGN_IDENTITY:--}
case "$mode" in
  development) ;;
  distribution)
    if [ "$identity" = - ]; then
      echo "Identité de distribution obligatoire" >&2
      exit 1
    fi
    # Résoudre un nom exact ou une empreinte complète, refuser les homonymes.
    identity=$(security find-identity -v -p codesigning | awk -F'"' -v wanted="$identity" '
      { split($1, prefix, " "); fingerprint=prefix[2] }
      length(fingerprint)==40 && ($2==wanted || fingerprint==toupper(wanted)) {
        match_count++; selected=fingerprint
      }
      END { if (match_count!=1) exit 1; print selected }') || {
        echo "Identité de distribution absente ou ambiguë" >&2
        exit 1
      }
    ;;
  *) echo "Mode macOS inconnu" >&2; exit 1 ;;
esac

verify_component() {
  codesign --verify --strict "$1"
  if [ "$mode" = distribution ]; then
    codesign --verify --strict -R="certificate leaf = H\"$identity\"" "$1"
    details=$(codesign -dv --verbose=4 "$1" 2>&1)
    printf '%s\n' "$details" | grep -Eq '^CodeDirectory .*flags=.*[(,]runtime[,)]' || {
      echo "Runtime renforcé absent" >&2
      exit 1
    }
  fi
}

sign_component() {
  codesign --force --options runtime --sign "$identity" "$1"
  verify_component "$1"
}
