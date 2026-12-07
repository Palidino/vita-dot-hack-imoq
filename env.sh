# VitaSDK environment for ~/Home/vita-dothack.
# Source this file: . "$HOME/Home/vita-dothack/env.sh"
export VITASDK="$HOME/vitasdk"
case ":${PATH}:" in
  *":${VITASDK}/bin:"*) ;;
  *) export PATH="${VITASDK}/bin:${PATH}" ;;
esac
