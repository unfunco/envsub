# envpipe

CLI tool for replacing placeholders in text with environment variables. It's
similar to [envsubst], with the addition of filters for things like defaults,
required values, and encoding.

## Getting started

### Installation and usage

```bash
brew tap unfunco/tap
brew trust --formula unfunco/tap/envpipe
brew install envpipe
```

Placeholders look like shell variables, with optional filters that run from left
to right.

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: stripe-credentials
  namespace: ${NAMESPACE|default(staging)}
data:
  STRIPE_SECRET_KEY: ${STRIPE_SECRET_KEY|trim|required("check secrets manager")|base64}
type: Opaque
```

envpipe reads from stdin and writes to stdout.

```bash
STRIPE_SECRET_KEY="$(aws secretsmanager get-secret-value \
  --secret-id staging/stripe/secret-key \
  --query SecretString \
  --output text)" \
  envpipe < secret.yaml | kubectl apply --server-side -f -
```

### Filters

| Filter              | Description                                                        |
|:--------------------|:-------------------------------------------------------------------|
| `base64`            | Encodes the value as base64.                                       |
| `default(value)`    | Uses the given value if the variable is unset or empty.            |
| `lower`             | Converts the value to lower case.                                  |
| `required(message)` | Fails if the variable is unset or empty, with an optional message. |
| `trim`              | Removes whitespace from the start and end of the value.            |
| `upper`             | Converts the value to upper case.                                  |

Without a `default` or `required` filter, a placeholder for an unset variable is
left as it is, with a warning on stderr. Use `$${NAME}` to output a literal
`${NAME}`.

## License

© 2019 [Daniel Morris]\
Made available under the terms of the [MIT License].

[daniel morris]: https://unfun.co
[envsubst]: https://www.gnu.org/software/gettext/manual/html_node/envsubst-Invocation.html
[mit license]: LICENSE.md
