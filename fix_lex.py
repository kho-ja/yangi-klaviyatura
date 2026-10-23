path = r'C:\Users\saidkhuja\kho-ja\yangi-klaviyatura\crates\engine\src\lib.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()
content = content.replace('"o\'zbek",', '"o\'zbek",\n                "yo\'l",\n                "yol",')
with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
print('lexicon updated')
