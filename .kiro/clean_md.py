import os
import re

INPUT_DIR = "steering"
OUTPUT_DIR = "clean-steering"

os.makedirs(OUTPUT_DIR, exist_ok=True)

def clean_markdown(text):
    # Remove trailing spaces
    text = re.sub(r"[ \t]+$", "", text, flags=re.MULTILINE)

    # Remove consecutive blank lines (keep max 1)
    text = re.sub(r"\n\s*\n\s*\n+", "\n\n", text)

    # Normalize bullet lists
    text = re.sub(r"^\s*[-*]\s+", "- ", text, flags=re.MULTILINE)

    # Normalize headings (ensure one space after #)
    text = re.sub(r"^(#+)([^\s#])", r"\1 \2", text, flags=re.MULTILINE)

    # Remove HTML comments
    text = re.sub(r"<!--.*?-->", "", text, flags=re.DOTALL)

    # Strip leading/trailing whitespace
    return text.strip() + "\n"

def process_file(in_path, out_path):
    with open(in_path, "r", encoding="utf-8", errors="ignore") as f:
        raw = f.read()

    cleaned = clean_markdown(raw)

    os.makedirs(os.path.dirname(out_path), exist_ok=True)

    with open(out_path, "w", encoding="utf-8") as f:
        f.write(cleaned)

    print("Cleaned:", in_path)

md_files = []
for root, _, files in os.walk(INPUT_DIR):
    for file in files:
        if file.lower().endswith(".md"):
            in_path = os.path.join(root, file)
            rel_path = os.path.relpath(in_path, INPUT_DIR)
            out_path = os.path.join(OUTPUT_DIR, rel_path)
            md_files.append((in_path, out_path))

print("Markdown files found:", len(md_files))

for in_path, out_path in md_files:
    process_file(in_path, out_path)

print("Done.")
