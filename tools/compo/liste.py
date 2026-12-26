import csv, collections, json, sys
csv.field_size_limit(10**8); K=[]; G=collections.Counter(); L=collections.Counter()
for r in csv.DictReader(open('P/PDMX/PDMX.csv')):
    L[r['license']]+=1
    if r['subset:deduplicated']!='True': continue
    if not (r['license_url'].startswith('https://creativecommons.org/publicdomain/')): continue
    try: b=float(r['song_length.bars']); n=int(r['n_notes']); sc=float(r['scale_consistency']); t=int(r['n_tracks'])
    except Exception: continue
    if b<8 or b>200 or n<60 or sc<.9 or n/b<2 or t>12: continue
    G[r['genres']]+=1; K.append(r['path'].replace('./data/','PDMX/data/'))
print(len(K),L.most_common(5),G.most_common(20)); open('garder.txt','w').write('\n'.join(K))
