#!/usr/bin/env python3
"""Add the RPN financial manual and key reference to the compiled HLP files.

Retains existing topics and context IDs. Greek is a new financial manual.
Run from the source root; only the Help files are written.
"""
import json,struct,copy,re
from pathlib import Path
import rebuild_help_reference_tables as h
from financial_help_media import reference_records

ROOT=Path(__file__).resolve().parents[1]
DATA=json.loads((ROOT/'Help/finance.json').read_text(encoding='utf8'))
NAMES=['CALC_EN','CALC_PT-BR','CALC_ES','CALC_EL']

def enc(text,codec):
    # WinHelp stores ANSI text; use readable notation for modern Unicode symbols.
    for a,b in {'₀':'0','ⱼ':'j','ˣ':'^x','√':'sqrt','Σ':'SUM','Δ':'delta','↔':'<>','↓':'v','→':'->','≤':'<=','≠':'!=','−':'-','–':'-','̄':'','̂':'','ŷ':'y','x̄':'x','×':'*','÷':'/'}.items():
        if codec=='cp1253' and a in ('Σ','Δ'): continue
        text=text.replace(a,b)
    return text.encode(codec)

def text_record(template,text,identity,codec):
    ld2=b'\0'+enc(text,codec)+b'\0'
    _,p=h.decode_signed_long(template.ld1,0)
    _,q=h.decode_unsigned_short(template.ld1,p)
    ld1=template.ld1[:p]+h.encode_unsigned_short(len(ld2))+template.ld1[q:]
    return h.Record(identity,None,None,0,template.record_type,ld1,ld2)

def btree(original,rows):
    head=bytearray(original[:38]);size=8192
    struct.pack_into('<H',head,4,size);struct.pack_into('<h',head,26,0)
    struct.pack_into('<h',head,28,-1);struct.pack_into('<hhhI',head,30,1,1,0,0) if False else None
    struct.pack_into('<hhI',head,30,1,1,len(rows))
    content=b''.join(rows);assert len(content)<=size-8
    return bytes(head)+struct.pack('<Hhhh',size-8-len(content),len(rows),-1,-1)+content+bytes(size-8-len(content))

def hash_context(name):
    v=0
    for c in name.upper():
        n=13 if c=='_' else ord(c)-48 if c.isdigit() and c!='0' else 10 if c=='0' else ord(c)-48
        v=(v*43+n)&0xffffffff
    return v if v<0x80000000 else v-0x100000000

def replace_stream(data,name,content):
    entries={e.name:e for e in h.parse_directory(data)};e=entries[name];offset=len(data)
    data+=h.p32(len(content)+9)+h.p32(len(content))+b'\0'+content
    struct.pack_into('<I',data,e.offset_field_abs,offset);struct.pack_into('<I',data,12,len(data))

def existing_navigation(data,entry,name):
    stream=h.internal_file(data,entry.file_offset);rows=[]
    for base in h.navigation_leaf_pages(data,stream):
        p=base+8
        for _ in range(h.i16(data,base+2)):
            if name=='|CONTEXT':rows.append(struct.unpack_from('<ii',data,p));p+=8
            else:
                offset=h.i32(data,p);p+=4;end=data.index(0,p);rows.append((offset,bytes(data[p:end])));p=end+1
    return rows

def build(index):
    name=NAMES[index];path=ROOT/'Help'/f'{name}.HLP';base=path if path.exists() else ROOT/'Help/CALC_EN.HLP'
    original=bytearray(base.read_bytes());entries={e.name:e for e in h.parse_directory(original)}
    original_records,_=h.parse_topic_records(h.internal_file(original,entries['|TOPIC'].file_offset))
    contexts=existing_navigation(original,entries['|CONTEXT'],'|CONTEXT')
    ids=existing_navigation(original,entries['|TopicId'],'|TopicId')
    if any(context==b'financial_mode' for _,context in ids) and index!=3:
        raise ValueError('Financial topics already present; restore the preceding source manual before rebuilding')
    table_records=original_records
    if index==3:
        english=(ROOT/'Help/CALC_EN.HLP').read_bytes()
        english_entries={e.name:e for e in h.parse_directory(english)}
        table_records,_=h.parse_topic_records(h.internal_file(english,english_entries['|TOPIC'].file_offset))
    table_template=max((r for r in table_records if r.record_type==0x23),key=lambda r:len(r.ld1))
    template_header=original_records[0];template_heading=original_records[1];template_body=original_records[5]
    codec='cp1253' if index==3 else 'cp1252'
    records=copy.deepcopy(original_records) if index!=3 else []
    if index==3:contexts=[];ids=[]
    topics=[('financial_mode',DATA['title'][index],DATA['guide'][index])]
    topics += [('hp_'+key, ('CE' if key=='clx' else key.upper()),texts[index]) for key,texts in DATA['keys'].items()]
    added=[]
    for context,title,body in topics:
        header=h.Record(context+'-header',None,None,0,0x21,template_header.ld1,enc(title if index!=3 else ('RPN' if context=='financial_mode' else 'CE' if context=='hp_clx' else context[3:].upper()),'cp1252')+b'\0')
        heading=text_record(template_heading,title,context,codec)
        records.extend([header,heading]);added.append((header,heading,context))
        if context=='financial_mode':
            records.extend(reference_records(index,table_template,template_heading,enc,text_record))
        for n,para in enumerate(body.split('\n\n')):
            records.append(text_record(template_body,para,f'{context}-body-{n}',codec))
    h.assign_positions(records);h.patch_topic_positions(records)
    if index!=3:
        translate=h.topic_offset_translator(original_records,records)
        h.patch_topic_offsets(records,translate)
        contexts=[(key,translate(offset)) for key,offset in contexts]
        ids=[(translate(offset),key) for offset,key in ids]
    anchors,_=h.build_anchors(records,False)
    for header,heading,context in added:
        ld1=bytearray(header.ld1);struct.pack_into('<ii',ld1,4,-1,-1)
        struct.pack_into('<i',ld1,12,sum(r.record_type==0x21 for r in records[:records.index(header)]))
        struct.pack_into('<ii',ld1,16,-1,heading.new_pos);header.ld1=bytes(ld1)
        contexts.append((hash_context(context),anchors[context]));ids.append((anchors[context],context.encode()))
    topic=h.rebuild_topic_stream(records)
    replace_stream(original,'|TOPIC',topic)
    for stream,rows in [('|CONTEXT',[struct.pack('<ii',k,v) for k,v in sorted(contexts)]),('|TopicId',[struct.pack('<i',v)+k+b'\0' for v,k in sorted(ids)])]:
        replace_stream(original,stream,btree(h.internal_file(original,entries[stream].file_offset).content,rows))
    system=h.internal_file(original,entries['|SYSTEM'].file_offset).content;updated=bytearray(system[:12]);p=12
    while p<len(system):
        kind,size=struct.unpack_from('<HH',system,p);payload=system[p+4:p+4+size];p+=4+size
        if kind==10:payload=(name+'.CNT').encode()+b'\0'
        if index==3:
            if kind==1:payload=b'OpenCalc - RPN\0'
            if kind==2:payload=b'OpenCalc\0'
            if kind==3:payload=struct.pack('<i',anchors['financial_mode'])
            if kind==9:payload=payload[:8]+struct.pack('<H',0x408)
            if kind==11:payload=bytes([0xA1])*len(payload)
        updated+=struct.pack('<HH',kind,len(payload))+payload
    replace_stream(original,'|SYSTEM',updated);path.write_bytes(original)
    cnt=ROOT/'Help'/f'{name}.CNT'
    if index!=3:
        try: previous=cnt.read_text(encoding='utf8')
        except UnicodeDecodeError: previous=cnt.read_text(encoding='cp1252')
    else: previous=f':Title {DATA["title"][index]}\n:Base {name}.HLP\n'
    previous+='\n1 '+DATA['title'][index]+'\n2 '+DATA['title'][index]+'=financial_mode\n'
    previous+=''.join(f'2 {"CE" if key=="clx" else key.upper()}=hp_{key}\n' for key in DATA['keys'])
    cnt.write_text(previous,encoding='utf8')
    check_entries={e.name:e for e in h.parse_directory(original)}
    checked,_=h.parse_topic_records(h.internal_file(original,check_entries['|TOPIC'].file_offset))
    blob=b'\0'.join(r.ld2 for r in checked)
    for texts in DATA['keys'].values():assert enc(texts[index],codec) in blob
    assert enc(DATA['guide'][index].split('\n\n')[0],codec) in blob
    print(name,len(checked),'records;',len(contexts),'contexts; verified all translated financial texts')

if __name__=='__main__':
    for index in range(4):build(index)
