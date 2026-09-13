"""Build WinHelp picture and table records for the current financial keypad."""
import json, struct
from pathlib import Path
from PIL import Image
import rebuild_help_reference_tables as h

ROOT=Path(__file__).resolve().parents[1]
REFERENCE=json.loads((ROOT/'Help/financial-reference.json').read_text(encoding='utf8'))

def unsigned_long(value):
    return struct.pack('<H',value*2) if value<32768 else struct.pack('<I',value*2+1)

def picture_record(path,identity):
    # Convert the actual GTK screenshot to the legacy WinHelp bitmap container.
    # Pixels are preserved; no mock-up or image resampling is involved.
    image=Image.open(path).convert('RGB')
    width,height=image.size
    stride=(width*3+3)//4*4
    pixels=image.tobytes('raw','BGR',stride,-1)
    header=b'\x06\x00'+unsigned_long(120)*2+h.encode_unsigned_short(1)+h.encode_unsigned_short(24)
    header+=b''.join(unsigned_long(v) for v in [width,height,0,0,len(pixels),0])
    header+=struct.pack('<II',len(header)+8,0)
    graphic=struct.pack('<HHI',0x506c,1,8)+header+pixels
    payload=b'\x01\x00'+graphic
    return h.Record(identity,None,None,0,0x03,h.encode_signed_long(len(payload))+payload,b'')

def table_record(template,headers,rows,identity,codec,encode):
    cells=h.parse_table_templates(template)
    ld1=bytearray(h.encode_signed_long(16)+h.encode_unsigned_short(0)+b'\x02\x01')
    ld1+=struct.pack('<HHHH',150,0,620,8)
    ld2=bytearray()
    for index,(left,right) in enumerate([headers]+rows):
        for column,text in enumerate([left,right]):
            cell=cells[column if index==0 else column+2]
            ld1+=struct.pack('<hB',column,0x20)+h.encode_signed_long(len(cell))+h.encode_unsigned_short(0)+cell
            ld2+=b'\0'+encode(text,codec)+b'\0'
    ld1+=struct.pack('<h',-1)
    return h.Record(identity,None,None,0,0x23,bytes(ld1),bytes(ld2))

def reference_records(index,table_template,heading_template,encode,text_record):
    codec='cp1253' if index==3 else 'cp1252'
    language=['en','pt','es','el'][index]
    records=[]
    for layer,title in zip(['normal','f','g'],REFERENCE['pictures']):
        identity='financial-picture-'+layer
        records.append(text_record(heading_template,title[index],identity+'-title',codec))
        records.append(picture_record(ROOT/'Help/screenshots'/f'{language}-{layer}.png',identity))
    headers=tuple(t[index] for t in REFERENCE['headers'])
    for number,section in enumerate(REFERENCE['sections']):
        identity=f'financial-table-{number}'
        records.append(text_record(heading_template,section['title'][index],identity+'-title',codec))
        rows=[(key,descriptions[index]) for key,descriptions in section['rows']]
        records.append(table_record(table_template,headers,rows,identity,codec,encode))
    return records
