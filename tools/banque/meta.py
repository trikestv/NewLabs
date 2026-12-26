import pyarrow.parquet as pq, pyarrow as pa, fsspec, time, sys, os
from concurrent.futures import ThreadPoolExecutor, as_completed
B='https://huggingface.co/datasets/benjamin-paine/freesound-laion-640k/resolve/main/data/'
F=[f'train-{i:05d}-of-01352.parquet' for i in range(1352)]+[f'test-{i:05d}-of-00123.parquet' for i in range(123)]
os.makedirs('m',exist_ok=True)
def one(n):
    o='m/'+n
    if os.path.exists(o): return n
    for k in range(5):
        try:
            fs=fsspec.filesystem('http',skip_instance_cache=True); f=fs.open(B+n,block_size=1<<17,cache_type='readahead'); p=pq.ParquetFile(f); m=p.metadata
            T=[]
            for g in range(m.num_row_groups):
                t=p.read_row_group(g,columns=['title','description','tags','username','freesound_id','license']); r=t.num_rows; c=m.row_group(g).column(0)
                t=t.append_column('rg',pa.array([g]*r)).append_column('ri',pa.array(range(r))).append_column('off',pa.array([c.dictionary_page_offset or c.data_page_offset]*r)).append_column('sz',pa.array([c.total_compressed_size]*r)); T.append(t)
            t=pa.concat_tables(T); t=t.append_column('file',pa.array([n]*t.num_rows)); pq.write_table(t,o+'.tmp'); os.rename(o+'.tmp',o); return n
        except Exception as e: err=e; time.sleep(1+k)
    return f'ECHEC {n} {err}'
t=time.time(); d=0
with ThreadPoolExecutor(24) as ex:
    for r in as_completed([ex.submit(one,n) for n in F]):
        d+=1; v=r.result()
        if v.startswith('ECHEC'): print(v)
        if d%150==0: print(d,round(time.time()-t),flush=True)
