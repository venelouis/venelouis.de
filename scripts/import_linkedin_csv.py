#!/usr/bin/env python3
"""Merge full LinkedIn CSV export (directory or .zip) into data/linkedin.json."""

from __future__ import annotations

import csv
import io
import json
import pathlib
import sys
import zipfile

DATA_PATH = pathlib.Path(__file__).resolve().parent.parent / "data" / "linkedin.json"


def read_csv_sources(source: pathlib.Path) -> dict[str, list[dict[str, str]]]:
    tables: dict[str, list[dict[str, str]]] = {}
    targets = {
        "Education.csv",
        "Certifications.csv",
        "Courses.csv",
        "Honors.csv",
        "Positions.csv",
        "Volunteering.csv",
        "Recommendations_Received.csv",
    }

    if source.is_file() and source.suffix.lower() == ".zip":
        with zipfile.ZipFile(source) as zf:
            for member in zf.namelist():
                name = pathlib.Path(member).name
                if name in targets:
                    with zf.open(member) as fh:
                        text = io.TextIOWrapper(fh, encoding="utf-8-sig", newline="")
                        tables[name] = list(csv.DictReader(text))
    elif source.is_dir():
        for path in source.rglob("*.csv"):
            if path.name in targets:
                with path.open("r", encoding="utf-8-sig", newline="") as fh:
                    tables[path.name] = list(csv.DictReader(fh))
    else:
        raise SystemExit(f"Invalid source path: {source}")

    return tables


def norm_key(value: str) -> str:
    return " ".join(value.lower().split())


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python3 scripts/import_linkedin_csv.py <linkedin-export-dir-or-zip>")

    source = pathlib.Path(sys.argv[1]).expanduser().resolve()
    tables = read_csv_sources(source)
    if not tables:
        raise SystemExit("No LinkedIn CSV files found (Education.csv, Certifications.csv, Courses.csv, Honors.csv, Positions.csv).")

    data = json.loads(DATA_PATH.read_text(encoding="utf-8"))
    data.setdefault("volunteering", [])
    data.setdefault("recommendations", [])
    added = {
        "education": 0,
        "certifications": 0,
        "honors": 0,
        "experience": 0,
        "volunteering": 0,
        "recommendations": 0,
    }

    edu_keys = {norm_key(f"{e['institution']}|{e['program_pt']}") for e in data["education"]}
    for row in tables.get("Education.csv", []):
        inst = (row.get("School Name") or "").strip()
        deg = (row.get("Degree Name") or row.get("Notes") or "Estudos").strip()
        start = (row.get("Start Date") or "").strip()
        end = (row.get("End Date") or "").strip()
        period = f"{start} – {end}".strip(" –") or "Concluído"
        if not inst:
            continue
        key = norm_key(f"{inst}|{deg}")
        if key in edu_keys:
            continue
        edu_keys.add(key)
        data["education"].append(
            {
                "institution": inst,
                "program_pt": deg,
                "program_en": deg,
                "period_pt": period,
                "period_en": period,
                "focus_pt": (row.get("Activities") or row.get("Notes") or "").strip(),
                "focus_en": (row.get("Activities") or row.get("Notes") or "").strip(),
                "featured": False,
            }
        )
        added["education"] += 1

    cert_keys = {norm_key(c["name"]) for c in data["linkedin_certifications"]}
    for row in tables.get("Certifications.csv", []):
        name = (row.get("Name") or "").strip()
        auth = (row.get("Authority") or "LinkedIn").strip()
        url = (row.get("Url") or "").strip() or None
        date = (row.get("Started On") or "").strip() or None
        if not name or norm_key(name) in cert_keys:
            continue
        cert_keys.add(norm_key(name))
        data["linkedin_certifications"].append(
            {"name": name, "issuer": auth, "date": date, "url": url}
        )
        added["certifications"] += 1

    for row in tables.get("Courses.csv", []):
        name = (row.get("Name") or "").strip()
        num = (row.get("Number") or "").strip()
        issuer = f"Course {num}".strip() if num else "LinkedIn Course"
        if not name or norm_key(name) in cert_keys:
            continue
        cert_keys.add(norm_key(name))
        data["linkedin_certifications"].append(
            {"name": name, "issuer": issuer, "date": None, "url": None}
        )
        added["certifications"] += 1

    honor_keys = {norm_key(h["title_pt"]) for h in data["honors"]}
    for row in tables.get("Honors.csv", []):
        title = (row.get("Title") or "").strip()
        desc = (row.get("Description") or "").strip()
        date = (row.get("Issued On") or "").strip()
        if not title or norm_key(title) in honor_keys:
            continue
        honor_keys.add(norm_key(title))
        data["honors"].append(
            {
                "title_pt": title,
                "title_en": title,
                "detail_pt": desc or date,
                "detail_en": desc or date,
            }
        )
        added["honors"] += 1

    exp_keys = {norm_key(f"{x['org']}|{x['role_en']}") for x in data["experience"]}
    for row in tables.get("Positions.csv", []):
        org = (row.get("Company Name") or "").strip()
        title = (row.get("Title") or "").strip()
        start = (row.get("Started On") or "").strip()
        end = (row.get("Finished On") or "Present").strip()
        desc = (row.get("Description") or "").strip()
        if not org or not title:
            continue
        key = norm_key(f"{org}|{title}")
        if key in exp_keys:
            continue
        exp_keys.add(key)
        data["experience"].append(
            {
                "org": org,
                "role_pt": title,
                "role_en": title,
                "period_pt": f"{start} – {end}".strip(" –"),
                "period_en": f"{start} – {end}".strip(" –"),
                "summary_pt": desc or org,
                "summary_en": desc or org,
                "featured": False,
            }
        )
        added["experience"] += 1

    vol_keys = {norm_key(f"{v['org']}|{v['role']}") for v in data["volunteering"]}
    for row in tables.get("Volunteering.csv", []):
        org = (row.get("Company Name") or "").strip()
        role = (row.get("Role") or "").strip()
        start = (row.get("Started On") or "").strip()
        end = (row.get("Finished On") or "Present").strip()
        desc = (row.get("Description") or "").strip()
        if not org or not role:
            continue
        key = norm_key(f"{org}|{role}")
        if key in vol_keys:
            continue
        vol_keys.add(key)
        data["volunteering"].append(
            {
                "org": org,
                "role": role,
                "period": f"{start} – {end}".strip(" –"),
                "description": desc,
            }
        )
        added["volunteering"] += 1

    rec_keys = {norm_key(f"{r['author']}|{r['text'][:40]}") for r in data["recommendations"]}
    for row in tables.get("Recommendations_Received.csv", []):
        if (row.get("Status") or "").strip().upper() != "VISIBLE":
            continue
        author = f"{(row.get('First Name') or '').strip()} {(row.get('Last Name') or '').strip()}".strip()
        title = (row.get("Job Title") or "").strip()
        company = (row.get("Company") or "").strip()
        text = (row.get("Text") or "").strip()
        if not author or not text:
            continue
        key = norm_key(f"{author}|{text[:40]}")
        if key in rec_keys:
            continue
        rec_keys.add(key)
        role_line = " · ".join(p for p in [title, company] if p)
        data["recommendations"].append(
            {
                "author": author,
                "role": role_line,
                "text": text,
            }
        )
        added["recommendations"] += 1

    DATA_PATH.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Merged LinkedIn CSVs into {DATA_PATH}: {added}")


if __name__ == "__main__":
    main()
