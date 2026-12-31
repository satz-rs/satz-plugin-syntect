# Releases

## Prepare a release

Each push to `master` runs [Release PR](../.github/workflows/release-pr.yml).
When changes qualify for a release, release-plz opens or updates the release
pull request. To retry, choose **Actions → Release PR → Run workflow** and
select `master`.

The GitHub App needs
access to this repository, with its ID and private key provided as
`APP_ID` and `APP_PRIVATE_KEY`. It needs permission to write contents
and pull requests.

Review the version, changelog, dependency changes and test results. Merging
the release-plz pull request approves the release. The release workflow
creates a tag and draft. The tag starts [Release artifacts](../.github/workflows/artifacts.yml).
It builds the Wasm module, records GitHub build provenance, signs it with
Cosign and verifies the uploaded files before making the draft public.
There is no crates.io publication.

To retry, run **Release artifacts** on the existing tag. If an uploaded file
differs from the rebuild, investigate the mismatch. Never replace a released
module under the same version.

## Verify a release

Use a current GitHub CLI and Cosign. In an empty directory, set `TAG` to
the release tag and `COMMIT` to the full commit ID you reviewed independently.
The release has one installable file and its signature bundle.

```sh
set -eu
: "${TAG:?Set the reviewed release tag}" "${COMMIT:?Set the reviewed commit ID}"
repo=satz-rs/satz-plugin-syntect
workflow="$repo/.github/workflows/artifacts.yml"
gh release download "$TAG" --repo "$repo" -p plugin.wasm -p plugin.wasm.sigstore.json
cosign verify-blob --bundle plugin.wasm.sigstore.json \
  --certificate-identity "https://github.com/$workflow@refs/tags/$TAG" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com plugin.wasm
gh attestation verify plugin.wasm --repo "$repo" \
  --signer-workflow "$workflow" --source-ref "refs/tags/$TAG" \
  --source-digest "$COMMIT" --deny-self-hosted-runners
sha256sum plugin.wasm
```

Only install the module if both checks pass. See the
[Cosign verification guide](https://docs.sigstore.dev/cosign/verifying/verify/)
and [GitHub CLI verification options](https://cli.github.com/manual/gh_attestation_verify).

## Registry review

A registry maintainer should pin the expected repository and workflow in
registry policy. Check the release against that policy and a reviewed commit
before adding the Wasm URL and SHA-256 to the catalogue. Verify the embedded
name, version and supported host range, and reject digest changes for any
previously accepted version. Keep the signature and provenance as review
evidence. The installer checks the downloaded bytes against the catalogue.
Today that requires trusting the configured catalogue.
