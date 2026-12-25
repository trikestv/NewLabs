"""Petit réseau de test pour la séparation (tests/fixtures) : mêmes entrées, mêmes sorties et mêmes poids externes que le vrai,
mais chaque « piste » n'est que le morceau multiplié par un nombre connu. Permet de vérifier toute la chaîne sans télécharger 136 Mo.
usage : python tools/build_jouet.py"""
import hashlib, json, numpy as np, onnx
from onnx import TensorProto as T, helper as H, numpy_helper as N
spec, mix = [.1, .2, 0, .1, 0, .05], [.1, .1, 0, .3, 0, .05]  # drums, bass, other, vocals, guitar, piano : 0,2 0,3 0 0,4 0 0,1
raw = np.array(spec + mix, 'f4').tobytes(); W = []
for k, (n, d) in enumerate((('a', [1, 6, 1, 1, 1]), ('b', [1, 6, 1, 1]))):
    t = onnx.TensorProto(name=n, data_type=T.FLOAT, dims=d, data_location=T.EXTERNAL)
    for q, v in (('location', 'poids'), ('offset', 24 * k), ('length', 24)): x = t.external_data.add(); x.key = q; x.value = str(v)
    W.append(t)
W += [N.from_array(np.array(s, 'i8'), n) for n, s in (('s1', [1, 1, 4, 2048, 336]), ('s2', [1, 1, 2, 343980]))]
g = H.make_graph([H.make_node('Reshape', ['spec', 's1'], ['x']), H.make_node('Mul', ['x', 'a'], ['zspec']), H.make_node('Reshape', ['mix', 's2'], ['y']), H.make_node('Mul', ['y', 'b'], ['zmix'])], 'jouet',
    [H.make_tensor_value_info('spec', T.FLOAT, [1, 4, 2048, 336]), H.make_tensor_value_info('mix', T.FLOAT, [1, 2, 343980])], [H.make_tensor_value_info('zspec', T.FLOAT, None), H.make_tensor_value_info('zmix', T.FLOAT, None)], W)
open('tests/fixtures/jouet.onnx', 'wb').write(H.make_model(g, opset_imports=[H.make_opsetid('', 17)], ir_version=8).SerializeToString()); open('tests/fixtures/jouet.poids', 'wb').write(raw)
json.dump({'url': 'https://huggingface.co/jouet.poids', 'octets': len(raw), 'sha256': hashlib.sha256(raw).hexdigest(), 'fenetre': 343980, 'pistes': ['drums', 'bass', 'other', 'vocals', 'guitar', 'piano']}, open('tests/fixtures/jouet.json', 'w'))
