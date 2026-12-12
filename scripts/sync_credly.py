#!/usr/bin/env python3
"""Sync public verified badges from Credly into data/credly_badges.json."""

from __future__ import annotations

import datetime as dt
import json
import pathlib
import urllib.request

PROFILE_URL = "https://www.credly.com/users/venelouis/badges"
BASE_API = "https://www.credly.com/users/venelouis/badges.json"
OUT_PATH = pathlib.Path(__file__).resolve().parent.parent / "data" / "credly_badges.json"

ISSUER_MAP = {
    "Amazon Web Services Training and Certification": ("AWS", "aws"),
    "Google Cloud": ("Google Cloud", "google-cloud"),
    "Cisco": ("Cisco", "cisco"),
    "Coursera": ("Coursera", "coursera"),
    "Certiprof": ("Certiprof", "certiprof"),
    "IBM SkillsBuild": ("IBM SkillsBuild", "ibm"),
    "The Linux Foundation": ("The Linux Foundation", "linux-foundation"),
    "OPSWAT": ("OPSWAT", "opswat"),
    "Pearson English Language Learning": ("Pearson", "pearson"),
}

FEATURED_NAMES = {
    "Associate Cloud Engineer Certification",
    "AWS Certified AI Practitioner",
    "AWS Certified Cloud Practitioner",
    "Google Cloud Cybersecurity Certificate",
    "Google AI Professional Certificate",
    "Certificado Profissional de Suporte em TI do Google",
    "CCNA: Enterprise Networking, Security, and Automation",
    "CyberOps Associate",
    "DevNet Associate",
    "LFQ102: Quantum Computing Essentials For Senior Leaders",
    "OPSWAT Introduction to Critical Infrastructure Protection (ICIP)",
    "Generative AI Professional Certification – GAIPC™",
}


def fetch_json(url: str) -> dict:
    req = urllib.request.Request(url, headers={"User-Agent": "venelouis.de-sync/1.0"})
    with urllib.request.urlopen(req, timeout=20) as resp:
        return json.loads(resp.read().decode("utf-8"))


def infer_category(name: str, issuer: str, skills: list[str]) -> str:
    text = f"{name} {issuer} {' '.join(skills)}".lower()
    if any(k in text for k in ("quantum", "lfq10")):
        return "Quantum"
    if any(k in text for k in ("cyber", "security", "ops", "opswat", "endpoint", "capc")):
        return "Cybersecurity"
    if any(k in text for k in ("ai", "genai", "gemini", "vertex", "ml", "machine learning")):
        return "AI & ML"
    if any(k in text for k in ("cloud", "aws", "terraform", "compute", "storage", "load balancing", "associate cloud")):
        return "Cloud"
    if any(k in text for k in ("ccna", "network", "devnet", "routing", "switching", "python")):
        return "Networking & Dev"
    return "Education & Leadership"


def normalize_issuer(raw_name: str) -> tuple[str, str]:
    if raw_name in ISSUER_MAP:
        return ISSUER_MAP[raw_name]
    slug = "".join(c.lower() if c.isalnum() else "-" for c in raw_name).strip("-")
    while "--" in slug:
        slug = slug.replace("--", "-")
    return raw_name, slug or "other"


def main() -> None:
    raw_badges: list[dict] = []
    next_url: str | None = f"{BASE_API}?page=1"
    visited: set[str] = set()

    while next_url and next_url not in visited:
        visited.add(next_url)
        payload = fetch_json(next_url)
        raw_badges.extend(payload.get("data", []))
        next_url = (payload.get("metadata") or {}).get("next_page_url")

    normalized: list[dict] = []
    seen_ids: set[str] = set()
    for item in raw_badges:
        badge_id = item.get("id")
        if not badge_id or badge_id in seen_ids:
            continue
        seen_ids.add(badge_id)

        bt = item.get("badge_template") or {}
        name = (bt.get("name") or "").strip()
        entities = (bt.get("issuer") or {}).get("entities") or []
        raw_issuer = (entities[0].get("entity") or {}).get("name", "Unknown") if entities else "Unknown"
        issuer, issuer_slug = normalize_issuer(raw_issuer.strip())

        skills = [
            s.get("name", "").strip()
            for s in (bt.get("skills") or [])
            if isinstance(s, dict) and s.get("name")
        ][:8]

        issued_at = item.get("issued_at_date") or ""
        expires_at = item.get("expires_at_date")
        category = infer_category(name, issuer, skills)
        featured = name in FEATURED_NAMES

        normalized.append(
            {
                "id": badge_id,
                "name": name,
                "issuer": issuer,
                "issuer_slug": issuer_slug,
                "issued_at": issued_at,
                "expires_at": expires_at,
                "url": f"https://www.credly.com/badges/{badge_id}/public_url",
                "category": category,
                "featured": featured,
                "skills": skills,
            }
        )

    normalized.sort(key=lambda b: (not b["featured"], -(int(b["issued_at"].replace("-", "")) if b["issued_at"] else 0), b["name"].lower()))

    output = {
        "synced_at": dt.date.today().isoformat(),
        "profile_url": PROFILE_URL,
        "total_count": len(normalized),
        "badges": normalized,
    }

    OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
    OUT_PATH.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Synced {len(normalized)} badges to {OUT_PATH}")


if __name__ == "__main__":
    main()
