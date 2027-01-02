# envpipe

## Getting started

### Installation and usage

```bash
brew tap unfunco/tap
brew trust --formula unfunco/tap/envpipe
brew install envpipe
```

```yaml
apiVersion: v1
kind: Secret
metadata:
  namespace: ${NAMESPACE|default(staging)}
  name: api-credentials
type: Opaque
data:
  DATABASE_URL: ${DATABASE_URL|trim|required("Set this in CI")|base64}
```

```bash
export DATABASE_URL="postgres://api:s3cret@db.internal:5432/api"
envpipe < in.yaml | kubectl apply -f -
```

## License

© 2019 [Daniel Morris]\
Made available under the terms of the [MIT License].

[daniel morris]: https://unfun.co
[mit license]: LICENSE.md
