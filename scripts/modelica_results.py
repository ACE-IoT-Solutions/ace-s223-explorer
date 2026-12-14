"""Read actual OpenModelica MAT results, including signed parameter aliases.

The MAT container is decoded by SciPy; this adapter follows OpenModelica's
published dataInfo layout, without computing or substituting physical values:
https://openmodelica.org/doc/OpenModelicaUsersGuide/v1.27.1/technical_details.html
"""
import csv
import numpy as np
from scipy.io import loadmat


def text(values):
    return ''.join(value.decode('utf8') if isinstance(value, bytes) else str(value)
                   for value in values).rstrip(' \x00')


def export_mat_csv(source, destination, variables):
    data = loadmat(source, chars_as_strings=False)
    if text(data['Aclass'][3]) != 'binTrans':
        raise ValueError('Expected OpenModelica binTrans result layout')
    names = [text(column) for column in data['name'].T]
    info = data['dataInfo']
    if info.shape[0] != 4 or info.shape[1] != len(names):
        raise ValueError('Malformed OpenModelica result index')
    times = np.asarray(data['data_2'][0], dtype=float)
    if not len(times) or not np.all(np.isfinite(times)) or np.any(np.diff(times) < 0):
        raise ValueError('Invalid actual simulation time axis')
    columns = {}
    for name in variables:
        if name == 'time':
            columns[name] = times
            continue
        if name not in names:
            raise ValueError(f'Missing executed output {name}')
        block, index = map(int, info[:2, names.index(name)])
        if block not in (1, 2) or index == 0:
            raise ValueError(f'Unsupported result reference for {name}')
        values = np.asarray(data[f'data_{block}'][abs(index)-1], dtype=float)
        if block == 1:
            # OpenModelica stores a constant parameter at the start/end only.
            # Both values must agree; never use a model input or native output.
            if not len(values) or not np.all(values == values[0]):
                raise ValueError(f'Nonconstant parameter result {name}')
            values = np.full(times.shape, values[0])
        if values.shape != times.shape or not np.all(np.isfinite(values)):
            raise ValueError(f'Incomplete/nonfinite executed output {name}')
        columns[name] = -values if index < 0 else values
    with open(destination, 'w', newline='') as stream:
        writer = csv.writer(stream, lineterminator='\n')
        writer.writerow(variables)
        writer.writerows(zip(*(columns[name] for name in variables)))
