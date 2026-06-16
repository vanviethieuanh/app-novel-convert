# 📚 app-novel-convert

**Chinese to Vietnamese novel converter**

A fast, extensible CLI tool written in Rust to convert Chinese text (Traditional/Simplified) into Vietnamese using structured dictionary mappings.

---

## 📦 Dictionaries Structure

```
dictionaries
├── 001_plain_Names.jsonl
├── 002_plain_VietPhrase.jsonl
├── 003_regex_LuatNhan.jsonl
└── 900_plain_PhienAm.jsonl
```

## 🧠 Dictionary Pipeline

Dictionaries are processed in order using filenames like `###_type_Name.jsonl`, which define:

- `###` → Load order
- `type` → Matching logic (`plain`, `regex`, `phonetic`)
- `Name` → Description

### 🧭 Order of Application

1. **001_plain_Names** – High-priority proper nouns
2. **002_plain_VietPhrase** – Common phrases / idioms
3. **003_regex_LuatNhan** – Structural grammar (regex)
4. **900_phonetic_PhienAm** – Last-resort phonetic translation

---

## 📁 Dictionary Format (JSONL)

Each line is a JSON object:

```json
{
  "source": "一寸光阴一寸金寸金难买寸光阴",
  "target": ["thời gian không thể mua được bằng tiền", "nhất thốn quang âm nhất thốn kim", "thốn kim nan mãi thốn quang âm"]
}
