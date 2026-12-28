#!/usr/bin/env bash
#
# Fetches the files that the tests tests/corpus_*.rs read, each from a pinned release or commit. sources.md says what they are.
#
#   LEKTON_CORPUS=<directory> bash tests/corpus/fetch.sh          # fetch what is missing or changed, then check it
#   LEKTON_CORPUS=<directory> bash tests/corpus/fetch.sh check    # check only, without the network
#
# They stay out of the repository because of their size and their licences. The files are data, and nothing that comes with them
# is ever run.
#
# A directory that the script has made carries the file .fetched-by-lekton. Only such a directory is ever replaced, so a
# directory of your own that has the name of a source is safe. Exit status 0 means that every directory is there and holds what
# it should.
set -uo pipefail

corpus="${LEKTON_CORPUS:?names the directory to fill}"
mode="${1:-fetch}"
mkdir -p "$corpus"

github=https://codeload.github.com
raw=https://raw.githubusercontent.com
river=https://github.com/RiverBench
web=https://data.dws.informatik.uni-mannheim.de/structureddata/2024-12/quads/classspecific
bliss=https://users.aalto.fi/~tjunttil/bliss/benchmarks
mckay=https://users.cecs.anu.edu.au/~bdm/data

# The directory, its digest, how to fetch it, the address, and the files to take. The digest is the SHA-256 of the sorted list of
# the files with their own, without the marker. `tar` and `zip` take the files that match from an archive, and `files` fetches
# each file below the address.
sources="
raptor ffdae9895144465f791caa15a88d09afa056f9e166aa3adda3abd23a645502b3 tar $github/dajobe/raptor/tar.gz/1ce705b5d143ebd5646de13db10d8bb437ae8946 */tests/*.nt */tests/*.nq */COPYING */LICENSE-2.0.txt */NOTICE
rdf-tests 7c491318988c63e38fe30ea0af225b650f98aa72c46cc501a16e6b79c3c703d1 tar $github/w3c/rdf-tests/tar.gz/d50a26826f57e04c356d5c30f47fc03125d2a370 *.nt *.nq */LICENSE.md
rdflib 05500adf2563cd99d70d8cb07dbcbbfde67921c14e615aaf24a899e89861dc44 tar $github/RDFLib/rdflib/tar.gz/7d93dfd8a1e27c9dce501b6b9367b965d937e8df */test/*.nt */test/*.nq */test/*.nquads */LICENSE
serd b5d94a738ed0ce156e84745623eeeeb76ebda23e016ef4e124e0441a448813eb tar $github/drobilla/serd/tar.gz/3c7e7b1c1376083c4236e95f13e4f495dfb2e5cc */test/*.nt */test/*.nq */COPYING
jena fa4cf7042461af15b6883d9727126e2cdec709d6b59922197e8955fab4c25183 files $raw/apache/jena/585bddb44f94f68cfaa2b04743f17803ed83fb03/jena-arq/testing/RIOT/Lang N-Triples/nested-500-triple-term.nt TriX/trix-04.nq TriX/trix-05.nq TriX/trix-06.nq TriX/trix-10.nq TriX/trix-11.nq TriX/trix-12.nq TriX/trix-13.nq TriX/trix-14.nq TriX/trix-15.nq TriX/trix-ns-1.nq TriX/trix-star-1.nq Turtle/turtle-eval-extra-01.nt Turtle/turtle-eval-extra-02.nt Turtle/turtle-eval-extra-03.nt
rdf4j 6bfd77f82d3d7b961971506b88aa2786b33d08dcb0c3c82b9b180e01aab75bec files $raw/eclipse-rdf4j/rdf4j/4c7bbed92f4795b9eadbcff6bb8ccb87d020c8b0/core rio/hdt/src/test/resources/test-orig.nt rio/nquads/src/test/resources/testcases/nquads/test1.nq rio/nquads/src/test/resources/testcases/nquads/test2.nq rio/turtle/src/test/resources/testcases/turtle/turtle-long-literals-test.nt sail/nativerdf/src/test/resources/nativestore-testdata/SES-1867/initialState.nq sail/nativerdf/src/test/resources/nativestore-testdata/SES-1867/newTriples.nt
schema-org d4bf543df4cae4f9f0b8482e9efeff13f06d2fff05ae010193378a1807ace07c files $raw/schemaorg/schemaorg/c302e440e62f159efed38987b74f716de77ec078/data/releases 8.0/ext-pending.nt 8.0/schema.nq 15.0/schemaorg-current-http.nt 30.1/schemaorg-all-https.nq
river-assist-iot-weather-graphs 442b304e48410cca7c74a12eb844499e2f68412e051226be38d46c7dad94b3ec files $river/dataset-assist-iot-weather-graphs/releases/download/v1.1.0 flat_10K.nq.gz
river-citypulse-traffic-graphs 20678c2813ef92408118203af646cd33ca9b0e3e17886b80dbe867f30478d99f files $river/dataset-citypulse-traffic-graphs/releases/download/v1.1.0 flat_10K.nq.gz
river-digital-agenda-indicators 1ac7d4d0e529d32310cf3aa798e5c06a6372d7caddeb571a96d0edd960eb4c3a files $river/dataset-digital-agenda-indicators/releases/download/v1.1.0 flat_10K.nt.gz
river-linked-spending d7616d9d372d66f824beadf8fc77abd541aa7afa419f319c5a73c339bd3260b5 files $river/dataset-linked-spending/releases/download/v1.1.0 flat_10K.nt.gz
river-lod-katrina bcb305337157a5e383e49417d470bf23453b8207daacddd0b2e29f93c053aff3 files $river/dataset-lod-katrina/releases/download/v1.1.0 flat_10K.nt.gz
river-muziekweb 622c26427bdb0f1e1811cefa158bd81459fb7f69b313858acbf993275aa83890 files $river/dataset-muziekweb/releases/download/v1.1.0 flat_10K.nt.gz
river-nanopubs 01598b8dce7119520e213ecdaa540f1d698e40a90c6e9424ad2b7c20cf5bcf88 files $river/dataset-nanopubs/releases/download/v1.1.0 flat_10K.nq.gz
river-officegraph e17a1fd2e65c47f3faa1ea0a868b94ae3d80deb660645354f4f47b98e8828754 files $river/dataset-officegraph/releases/download/v1.0.0 flat_10K.nt.gz
river-openaire-lod 85a8aa3695ce5fdef7ed4ca6a551d213170774cbc524cf87cd1ca9f66c3a2ea9 files $river/dataset-openaire-lod/releases/download/v1.1.0 flat_10K.nt.gz
river-osm2rdf-denmark 0fa1a437e8b36114eab456aa06b67de2cecd1aceb82cd40b169331a3c7a0dd64 files $river/dataset-osm2rdf-denmark/releases/download/v1.0.0 flat_10K.nt.gz
river-politiquices c43157d7dd09c37c46e81150990aa05d266c3ee04196f0ba5fd5b63f14bbedee files $river/dataset-politiquices/releases/download/v1.1.0 flat_10K.nt.gz
river-yago-annotated-facts 6ecbac3078f034be3f5171e0157864847682d7fb7e3467e727f7149c33815702 files $river/dataset-yago-annotated-facts/releases/download/v2.0.0 flat_10K.nt.gz
web-lakes 3ae9dd2d710c890570119e67eb6cb8baad08380c3cb91f2d7b4ad3d0dc11e3ff files $web/LakeBodyOfWater part_0.gz
web-mountains 132aa10f5212ea8292695cca5ba425b863153016b69a83d59b7e64a8aca8d82a files $web/Mountain part_0.gz
web-rivers 526db22ab12a968729bae8a0ba4b086596a7dd76724bf55e6bd1e473641574f9 files $web/RiverBodyOfWater part_0.gz
strongly-regular 919b2a08ce36d550c373a31865d80fad14cb81cfe286d623a7fc7f044ed886bf files $mckay sr251256.g6 sr261034.g6 sr281264.g6 sr291467.g6 sr351899.g6 sr361446.g6 sr401224.g6
small-graphs 27ca1c4e8dc5a8f853ff28e7f09ba30010ee09172e518d2df28fc7d9e999649d files $mckay graph7.g6 graph8.g6
graphs-ag bf2b27fc950e4fe5cdf57851afc811a870c27ce2873d5837d1a3882e49a85043 zip $bliss/ag.zip *
graphs-cfi 355314a6846332018e1cab1644dca3329b45dab2a555fd13c57d06fe935ad0ec zip $bliss/cfi.zip *
graphs-cmz 2d781b92684f6f1c8d909593e02a21de2e3cd0fa40e3426abd9314c14c965eb8 zip $bliss/cmz.zip *
graphs-grid 788269055aa78d3af385944037ddac9200ffedf59d630e61aba894a118f1b01f zip $bliss/grid.zip *
graphs-grid-w 6bd7f8945618ffb6ce05976ba42e79407eb0b66d56cb1aef5a3a2b860f4ad7fb zip $bliss/grid-w.zip *
graphs-had 52b0d2895917df1659df6dcabc8405f01f433c8ff4f81477e36edd0c1060385e zip $bliss/had.zip had/had-[4-9]? had/had-10?
graphs-had-sw 846d4aa21a684497fb7f3a98505727db4a1bfd432efd1032467d8103c5a4a15b zip $bliss/had-sw.zip *
graphs-k e207ba383dfb12b8c443521f1662286ec19d1f8969315f1ced2389828e35adb3 zip $bliss/k.zip *
graphs-kef 5575740086740f3dbc88c620fab56819b8538251d55f1d1f757c83740f6fa885 zip $bliss/kef.zip *
graphs-latin 077585251922d5432b5c00db8d7c6d110aa511d50ceacdc848e53a2596b43988 zip $bliss/latin.zip *
graphs-latin-sw 9c8b758217cb9ee00fd435b3a0adee80c3f41a6fc4b2cc9f55ded15959e93f6e zip $bliss/latin-sw.zip latin-sw/latin-sw-1?-*
graphs-lattice cee967954e131a5fc4348aa0438cadfc465de6f93d5daf57fb81d9f034859568 zip $bliss/lattice.zip *
graphs-mz 548b7b6b5be0b644038e6b8e91d0f481befc73aadcef6380669d03ce5e1bfa80 zip $bliss/mz.zip *
graphs-mz-aug 3a597caa2fd017c9defa2e085e14bd5990a43d4d25d103826883044709fa8cd8 zip $bliss/mz-aug.zip *
graphs-mz-aug2 d37c9285ff8b61efdfdb693c72c194169af9ea9c94fa814297e5800e2cc30e18 zip $bliss/mz-aug2.zip *
graphs-paley af6121d19e4390ab140ac8da1dc2d77020705265858df90dd3d06bb793fa478c zip $bliss/paley.zip *
graphs-pg e87fbb077d872a1ead1ecd3223a4a5ab07d4ce00c7d4aa9f8e48544001b3c956 zip $bliss/pg.zip *
graphs-pp 16a39b57f0a7d9d340379f5d1e36257f4b7c9400be6dbaa6c8db2289ec891df9 zip $bliss/pp.zip pp/pp-[2-9]-* pp/pp-1?-* pp/pp-25-[1-9]
graphs-rnd-3-reg 6afbab322cb08ee7d5e6a5721afba740b12dcdbd2a838a2c9f9383aee3ae5f29 zip $bliss/rnd-3-reg.zip rnd-3-reg/rnd-3-reg-?000-[1-3]
graphs-sts 255db7eb60d0a0f3f18d1556f54f5fe24ffea159967ecb6a2e235c0e8f529c4f zip $bliss/sts.zip *
graphs-sts-sw bb0a10c3577e8dcd7455d4574ad14246a695f80d92fdc25244d4c04845262f0b zip $bliss/sts-sw.zip sts-sw/sts-sw-[1-3]?-*
graphs-triang 008d28dc14f114176477e0aa218fc3ceed46e10fab35a9c23274ea0bfd40a08b zip $bliss/triang.zip *
"

marker=.fetched-by-lekton

digest() { # DIRECTORY
  (cd "$1" && find . -type f ! -path "./$marker" -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 | shasum -a 256 | cut -d ' ' -f 1)
}

matches() { # DIRECTORY DIGEST
  [ -d "$corpus/$1" ] && [ "$(digest "$corpus/$1")" = "$2" ]
}

is_replaceable() { # DIRECTORY: whether it is missing, or made by this script
  [ ! -e "$corpus/$1" ] || [ -f "$corpus/$1/$marker" ] && return 0
  echo "FAIL  $corpus/$1 was not made by this script and does not match its digest, so it stays as it is. Move it away," \
    "or let LEKTON_CORPUS name another directory"
  return 1
}

download() { # URL FILE
  curl --fail --silent --show-error --location --retry 5 --retry-all-errors --max-time 900 --output "$2" "$1"
}

fetch() ( # DIRECTORY KIND ADDRESS FILES, in a shell of its own, so that the trap is its own
  name="$1" kind="$2" address="$3"
  read -r -a wanted <<< "$4"
  work="$(mktemp -d "$corpus/.fetch-XXXXXX")" || exit 1
  trap 'rm -rf "$work"' EXIT
  mkdir "$work/files"
  case "$kind" in
    files)
      for file in "${wanted[@]}"; do
        download "$address/$file" "$work/files/${file##*/}" || exit 1
      done
      ;;
    tar)
      # GNU tar takes a pattern only when it is told to, and bsdtar always does.
      [[ "$(tar --version)" == *'GNU tar'* ]] && wanted=(--wildcards "${wanted[@]}")
      download "$address" "$work/archive" || exit 1
      tar -xzf "$work/archive" -C "$work/files" --strip-components 1 --no-same-owner "${wanted[@]}" || exit 1
      ;;
    zip)
      download "$address" "$work/archive" || exit 1
      unzip -q "$work/archive" "${wanted[@]}" -d "$work/files" || exit 1
      ;;
    *)
      echo "FAIL  $kind is no way to fetch $name"
      exit 1
      ;;
  esac
  find "$work/files" -type l -delete
  touch "$work/files/$marker" && rm -rf "${corpus:?}/$name" && mv "$work/files" "$corpus/$name"
)

# The files to take are patterns for tar and unzip, and never for the shell.
set -f
if [ "$mode" != check ]; then
  while read -r name expected kind address wanted; do
    [ -n "$name" ] || continue
    matches "$name" "$expected" && continue
    while [ "$(jobs -rp | wc -l)" -ge 4 ]; do sleep 0.2; done
    is_replaceable "$name" && fetch "$name" "$kind" "$address" "$wanted" &
  done <<< "$sources"
  wait
fi

failed=0
while read -r name expected _; do
  [ -n "$name" ] || continue
  if matches "$name" "$expected"; then
    echo "ok    $name"
  else
    echo "FAIL  $name is missing or does not match its digest"
    failed=1
  fi
done <<< "$sources"
exit $failed
