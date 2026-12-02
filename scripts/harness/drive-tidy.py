#!/usr/bin/env python3
"""drive-tidy.py: the harness rigs' Drive housekeeping, run before a rig seeds.

Finds (or makes) the rig's own folder at the Drive's root and prints its id.
Then every document named by PATTERN whose run tag (the pattern's "tag"
group) is not --keep, at the root or in that folder, is an earlier run's:
it is trashed, or, when the instance will not trash it for this token (a
trash can ask for a stepped-up session), moved into the --earlier folder
inside the rig's folder. A document whose name the pattern does not match
is never touched.

  drive-tidy.py --base URL --token-file FILE --folder NAME --earlier NAME
                --keep TAG --pattern REGEX

--token-file is the JSON POST /v1/auth/bridge/pat answers ({"token": ...}).
"""
import argparse
import json
import re
import sys
import urllib.error
import urllib.parse
import urllib.request


def call(base, token, method, route, body=None):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(base + route, data=data, method=method)
    request.add_header("Authorization", "Bearer " + token)
    if data is not None:
        request.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(request, timeout=30) as answer:
            raw = answer.read()
            return answer.status, (json.loads(raw) if raw else {})
    except urllib.error.HTTPError as error:
        return error.code, {}


def listing(base, token, folder):
    """Every document directly in FOLDER (None: the root), page by page."""
    documents, folders, cursor = [], [], None
    while True:
        query = {"limit": "200"}
        if folder:
            query["folder"] = folder
        if cursor:
            query["cursor"] = cursor
        status, page = call(base, token, "GET", "/api/v1/documents?" + urllib.parse.urlencode(query))
        if status // 100 != 2:
            sys.exit("GET /api/v1/documents answered %d" % status)
        documents.extend(page.get("documents", []))
        folders.extend(page.get("folders", []))
        cursor = page.get("next_cursor")
        if not cursor:
            return documents, folders


def ensure_folder(base, token, name, parent):
    route = "/api/v1/document-folders" + ("?" + urllib.parse.urlencode({"folder": parent}) if parent else "")
    status, page = call(base, token, "GET", route)
    if status // 100 != 2:
        sys.exit("GET %s answered %d" % (route, status))
    for folder in page.get("folders", []):
        if folder.get("name") == name and (folder.get("parent_id") or None) == parent:
            return folder["id"]
    body = {"name": name}
    if parent:
        body["parent_id"] = parent
    status, made = call(base, token, "POST", "/api/v1/document-folders", body)
    if status // 100 != 2:
        sys.exit("POST /api/v1/document-folders answered %d" % status)
    print("made folder %s" % name, file=sys.stderr)
    return made["id"]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", required=True)
    parser.add_argument("--token-file", required=True)
    parser.add_argument("--folder", required=True)
    parser.add_argument("--earlier", required=True)
    parser.add_argument("--keep", required=True)
    parser.add_argument("--pattern", required=True)
    args = parser.parse_args()
    base = args.base.rstrip("/")
    token = json.load(open(args.token_file))["token"]
    pattern = re.compile(args.pattern)
    if "tag" not in pattern.groupindex:
        sys.exit("--pattern has no (?P<tag>...) group")
    folder = ensure_folder(base, token, args.folder, None)
    earlier = None
    for where in (None, folder):
        documents, _ = listing(base, token, where)
        for document in documents:
            match = pattern.match(document.get("name", ""))
            if not match or match.group("tag") == args.keep:
                continue
            route = "/api/v1/documents/" + document["id"]
            status, _ = call(base, token, "DELETE", route)
            if status // 100 == 2:
                print("trashed %s" % document["name"], file=sys.stderr)
                continue
            if earlier is None:
                earlier = ensure_folder(base, token, args.earlier, folder)
            status, _ = call(base, token, "PATCH", route, {"folder_id": earlier})
            # Why: a bearer token is an agent to the documents service, which
            # may neither trash nor move what a person owns; the run's own
            # folder still holds this run's documents, the old ones stay put.
            if status // 100 != 2:
                print("left %s in place (move answered %d)" % (document["name"], status), file=sys.stderr)
                continue
            print("moved %s to %s" % (document["name"], args.earlier), file=sys.stderr)
    print(folder)


if __name__ == "__main__":
    main()
