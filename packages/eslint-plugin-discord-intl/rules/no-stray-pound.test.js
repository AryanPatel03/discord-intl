const { RuleTester } = require('eslint');
const { NoStrayPound } = require('./native-rules');

const ruleTester = new RuleTester({
  parserOptions: { ecmaVersion: 2015, sourceType: 'module' },
});

function definition(value) {
  return {
    filename: 'en-US.messages.js',
    code: `import {defineMessages} from '@discord/intl';
      export default defineMessages({ A: '${value}' });`,
  };
}

ruleTester.run('no-stray-pound', NoStrayPound, {
  valid: [
    definition('{n, plural, one {# month} other {# months}}'),
    definition('{n, number}ヶ月'),
    definition(String.raw`\\# months`),
  ],
  invalid: [
    {
      ...definition('#ヶ月'),
      errors: [{ message: 'No plural count is available for #' }],
    },
  ],
});
