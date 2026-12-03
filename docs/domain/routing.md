# Routing

Rules use a hostname's lowercase ASCII representation with a terminal dot
removed. Exact hosts have no subdomain expansion. Entries in `domains` match
the domain and its subdomains at a label boundary. A pattern's `*` consumes
characters inside one label; leading `**.` permits additional labels.
The first matching rule wins. The browser profile configured as default handles
the remaining HTTP(S) URLs. The shipped defaults and examples use neutral values.
