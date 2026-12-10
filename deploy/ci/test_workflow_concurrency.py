"""Check the workflow concurrency groups and cancellation rules."""

import re
import unittest
from pathlib import Path

WORKFLOWS = Path(__file__).resolve().parents[2] / '.github' / 'workflows'
PUSH_SHA_OR_REF = "${{ github.event_name == 'push' && github.sha || github.ref }}"
PULL_REQUEST_ONLY = "${{ github.event_name == 'pull_request' }}"
FIRST_SHA = 'a' * 40
SECOND_SHA = 'b' * 40


def concurrency_fields(workflow):
    """Read the top-level block and its two plain scalar fields."""
    lines = workflow.splitlines()
    headers = [i for i, line in enumerate(lines) if re.match(r'^concurrency *:', line)]
    if len(headers) != 1:
        raise ValueError('Require exactly one top-level concurrency block.')
    header, = headers
    if not re.fullmatch(r'concurrency *: *(?:#.*)?', lines[header]):
        raise ValueError('Require a block mapping for concurrency.')

    fields = {}
    for line in lines[header + 1:]:
        if not line.strip() or line.lstrip().startswith('#'):
            continue
        if not line.startswith(' '):
            break
        entry = re.split(r' +#', line, maxsplit=1)[0].rstrip()
        field = re.fullmatch(r'  (group|cancel-in-progress): +(.+)', entry)
        if field is None:
            raise ValueError(f'Unsupported concurrency field. {line.strip()}')
        key, value = field.groups()
        if key in fields:
            raise ValueError(f'Duplicate concurrency field {key}.')
        fields[key] = value
    if fields.keys() != {'group', 'cancel-in-progress'}:
        raise ValueError('Require both concurrency fields.')
    return fields


def evaluate_group(group, prefix, event, ref, sha):
    if group != f'{prefix}-{PUSH_SHA_OR_REF}':
        raise ValueError(f'Unsupported group expression. {group}')
    key = sha if event == 'push' else ref
    return f'{prefix}-{key}'


def evaluate_cancellation(expression, event):
    if expression != PULL_REQUEST_ONLY:
        raise ValueError(f'Unsupported cancel-in-progress expression. {expression}')
    return event == 'pull_request'


class WorkflowConcurrencyTests(unittest.TestCase):
    def test_pushes_get_distinct_groups(self):
        self.check_groups('push', 'refs/heads/main', self.assertNotEqual,
                          'Two pushes with different commits share one group.')

    def test_pull_request_commits_share_one_group(self):
        self.check_groups('pull_request', 'refs/pull/42/merge', self.assertEqual,
                          'Two commits on one pull request get different groups.')

    def test_dispatches_share_one_group(self):
        self.check_groups('workflow_dispatch', 'refs/heads/release/x', self.assertEqual,
                          'Two dispatches on one branch get different groups.')

    def check_groups(self, event, ref, compare, message):
        for prefix in ('ci', 'playwright'):
            with self.subTest(workflow=f'{prefix}.yml'):
                workflow = (WORKFLOWS / f'{prefix}.yml').read_text(encoding='utf-8')
                group = concurrency_fields(workflow)['group']
                first = evaluate_group(group, prefix, event, ref, FIRST_SHA)
                second = evaluate_group(group, prefix, event, ref, SECOND_SHA)
                compare(first, second, message)

    def test_only_pull_requests_cancel_in_progress(self):
        for prefix in ('ci', 'playwright'):
            workflow = (WORKFLOWS / f'{prefix}.yml').read_text(encoding='utf-8')
            expression = concurrency_fields(workflow)['cancel-in-progress']
            for event, expected in (
                ('push', False), ('pull_request', True), ('workflow_dispatch', False),
            ):
                with self.subTest(workflow=f'{prefix}.yml', event=event):
                    self.assertIs(evaluate_cancellation(expression, event), expected)

    def test_rejects_commit_key_for_every_event(self):
        with self.assertRaisesRegex(ValueError, 'Unsupported group expression'):
            evaluate_group('ci-${{ github.sha }}', 'ci', 'pull_request',
                           'refs/pull/42/merge', FIRST_SHA)

    def test_rejects_literal_true(self):
        with self.assertRaisesRegex(ValueError, 'Unsupported cancel-in-progress expression'):
            evaluate_cancellation('true', 'push')


if __name__ == '__main__':
    unittest.main()
