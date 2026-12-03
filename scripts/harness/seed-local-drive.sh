#!/usr/bin/env bash
# shellcheck disable=SC2154,SC2034
# seed-local-drive.sh: the Drive part of seed-local.sh (sourced after
# seed-lib.sh). Two folders ("Team space", "Client work") and five documents
# of mixed formats, as the admin: Markdown, plain text, CSV (read as text),
# HTML and Word. The name's extension picks the format. Sharing is a
# person's act that core refuses to a script's bridge credential, so nothing
# here is shared. A format the instance's
# content checks refuse is noted and, for the Word file, replaced by a
# Markdown document, so five documents land either way.

# ensure_root_folder NAME: sets $folder_id, seeding the folder when absent.
ensure_root_folder() {
    api GET /api/v1/documents
    folder_id="$(json 'next((f["id"] for f in doc["folders"] if f["name"] == arg[0]), None)' "$1")"
    if [ -n "$folder_id" ]; then
        row found "folder $1"
        return
    fi
    post_json /api/v1/document-folders "{\"name\": $(str "$1")}"
    folder_id="$(json 'doc["id"]')"
    row seeded "folder $1"
}

# upload_doc NAME FOLDER FILE MIME: imports FILE as NAME unless the folder has
# it; $doc_id is the document's id, empty when the import was refused.
upload_doc() {
    local name="$1" folder="$2" file="$3" mime="$4" status
    api GET "/api/v1/documents?folder=$folder&limit=200"
    doc_id="$(json 'next((d["id"] for d in doc["documents"] if d["name"] == arg[0]), None)' "$name")"
    if [ -n "$doc_id" ]; then
        row found "document $name"
        return
    fi
    status="$(curl -sS -o "$work/soft" -w '%{http_code}' -X POST -H "Authorization: Bearer $token" \
        -F "file=@$file;type=$mime" --form-string "name=$name" --form-string "folder_id=$folder" \
        "$instance/api/v1/documents")" || status=000
    case "$status" in
        2??)
            doc_id="$(jf "$work/soft" 'doc["document"]["id"]')"
            row seeded "document $name"
            ;;
        *)
            doc_id=""
            row skipped "document $name refused with $status: $(soft_note)"
            ;;
    esac
}

# make_docx FILE: a minimal one-paragraph Word document.
make_docx() {
    python3 -I -c '
import sys, zipfile
parts = {
    "[Content_Types].xml": "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>",
    "_rels/.rels": "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>",
    "word/document.xml": "<?xml version=\"1.0\" encoding=\"UTF-8\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body><w:p><w:r><w:t>Client summary</w:t></w:r></w:p><w:p><w:r><w:t>Two workshops held, one pilot team signed off, rollout planned for next quarter.</w:t></w:r></w:p></w:body></w:document>",
}
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as z:
    for name, body in parts.items():
        z.writestr(name, body)' "$1"
}

seed_drive() {
    local team client
    ensure_root_folder "Team space"
    team="$folder_id"
    ensure_root_folder "Client work"
    client="$folder_id"

    printf '# Team handbook\n\nHow the team works: reviews, releases and on-call.\n\n## Reviews\n\nEvery change needs one review.\n' >"$work/handbook.md"
    upload_doc "Handbook.md" "$team" "$work/handbook.md" text/markdown
    printf 'Weekly sync, Tuesday\n\n- Rollout plan agreed\n- Billing export moved to 02:00 UTC\n- Next review on Friday\n' >"$work/notes.txt"
    upload_doc "Meeting notes.txt" "$team" "$work/notes.txt" text/plain
    printf 'item,owner,amount\nWorkshop venue,Ada,1200\nLicences,Grace,3400\nTravel,Linus,860\n' >"$work/budget.csv"
    upload_doc "Budget.csv" "$team" "$work/budget.csv" text/csv
    printf '<!doctype html>\n<html><head><meta charset="utf-8"><title>Pitch</title></head><body><h1>Pitch</h1><p>One workspace for the team and its agents.</p></body></html>\n' >"$work/pitch.html"
    upload_doc "Pitch.html" "$client" "$work/pitch.html" text/html
    make_docx "$work/summary.docx"
    upload_doc "Summary.docx" "$client" "$work/summary.docx" application/vnd.openxmlformats-officedocument.wordprocessingml.document
    if [ -z "$doc_id" ]; then
        printf '# Client summary\n\nTwo workshops held, one pilot team signed off.\n' >"$work/summary.md"
        upload_doc "Summary.md" "$client" "$work/summary.md" text/markdown
    fi

}
