import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {MessageProcessor} from '@a2ui/web_core/v1_0';
import {basicCatalog} from '@a2ui/web_core/catalogs/basic/v1';

const here = path.dirname(fileURLToPath(import.meta.url));
const messagesPath = process.env.A2UI_MESSAGES ?? path.join(here, '..', 'messages.json');
const messages = JSON.parse(fs.readFileSync(messagesPath, 'utf8'));

const errors = [];
const processor = new MessageProcessor([basicCatalog], undefined, {
  version: '1.0',
  errorHandler: (error) => errors.push(error),
});

processor.processMessages(messages);
const surface = processor.model.getSurface('flight');
assert(surface, 'upstream web_core created the surface');
assert.equal(surface.protocolVersion, '1.0');
assert.equal(surface.componentsModel.get('root').type, 'Card');
assert.equal(surface.dataModel.get('/flight/status'), 'Boarding');
assert.equal(errors.length, 0, JSON.stringify(errors));

let action;
const subscription = surface.onAction.subscribe((payload) => {
  action = payload;
});
await surface.dispatchAction(
  {name: 'refreshFlight', context: {}},
  'root_child_children_2',
);
subscription.unsubscribe();
assert.equal(action.name, 'refreshFlight');
assert.equal(action.sourceComponentId, 'root_child_children_2');

processor.processMessages({
  version: '1.0',
  updateDataModel: {surfaceId: 'flight', path: '/flight/status', value: 'Delayed'},
});
assert.equal(surface.dataModel.get('/flight/status'), 'Delayed');

processor.processMessages({version: '1.0', deleteSurface: {surfaceId: 'flight'}});
assert.equal(processor.model.getSurface('flight'), undefined);

console.log('interop ok: upstream web_core 1.0 processed', messages.length, 'agent message(s)');
processor.dispose();
