import { isUndefined } from 'lodash';
import { ChangeEvent, FormEvent, useState } from 'react';

import API from '../../api';
import { DEFAULT_MAILING_LIST_FREQUENCY, MAILING_LIST_FREQUENCY_OPTIONS } from '../../data';
import { Error, MailingListFrequency } from '../../types';
import styles from './MailingList.module.css';

type Status = { kind: 'success' | 'info' | 'error'; message: string };

const MailingList = () => {
  const [email, setEmail] = useState<string>('');
  const [frequency, setFrequency] = useState<MailingListFrequency>(DEFAULT_MAILING_LIST_FREQUENCY);
  const [isSubmitting, setIsSubmitting] = useState<boolean>(false);
  const [status, setStatus] = useState<Status | undefined>();

  const onSubmit = async (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    setIsSubmitting(true);
    setStatus(undefined);
    try {
      const res = await API.joinMailingList(email.trim(), frequency);
      if (res.success) {
        setStatus({
          kind: 'success',
          message: res.message || "You're subscribed! We'll email you about new opportunities.",
        });
        setEmail('');
      } else {
        setStatus({ kind: 'info', message: res.message || 'This email is already subscribed.' });
      }
    } catch (err) {
      const message = (err as Error).message;
      setStatus({
        kind: 'error',
        message: !isUndefined(message) ? message : 'Something went wrong. Please try again later.',
      });
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <section className={`py-4 py-md-5 ${styles.wrapper}`} aria-labelledby="mailing-list-title">
      <div className="container-lg px-4 px-lg-0 text-center">
        <h2 id="mailing-list-title" className="h3 text-dark fw-semibold mb-2">
          Stay up to date
        </h2>
        <p className={`mx-auto mb-4 ${styles.legend}`}>
          Get new <span className="fw-semibold">Cloud Native</span> contribution opportunities delivered to your inbox.
        </p>

        <form className={`d-flex flex-column flex-md-row mx-auto gap-2 ${styles.form}`} onSubmit={onSubmit}>
          <label htmlFor="mailing-list-email" className="visually-hidden">
            Email address
          </label>
          <input
            id="mailing-list-email"
            type="email"
            className="form-control rounded-0 flex-grow-1"
            placeholder="you@example.com"
            autoComplete="email"
            value={email}
            onChange={(e: ChangeEvent<HTMLInputElement>) => setEmail(e.target.value)}
            disabled={isSubmitting}
            required
          />

          <label htmlFor="mailing-list-frequency" className="visually-hidden">
            How often
          </label>
          <select
            id="mailing-list-frequency"
            className={`form-select rounded-0 ${styles.select}`}
            value={frequency}
            onChange={(e: ChangeEvent<HTMLSelectElement>) =>
              setFrequency(Number(e.target.value) as MailingListFrequency)
            }
            disabled={isSubmitting}
          >
            {MAILING_LIST_FREQUENCY_OPTIONS.map((opt) => (
              <option key={opt.value} value={opt.value}>
                {opt.label}
              </option>
            ))}
          </select>

          <button
            type="submit"
            className="btn btn-md rounded-0 btn-primary text-uppercase text-nowrap"
            disabled={isSubmitting}
          >
            {isSubmitting ? 'Subscribing…' : 'Subscribe'}
          </button>
        </form>

        <div className={`mt-3 ${styles.status}`} role="status" aria-live="polite">
          {status && (
            <span
              className={
                status.kind === 'success' ? 'text-success' : status.kind === 'error' ? 'text-danger' : 'text-muted'
              }
            >
              {status.message}
            </span>
          )}
        </div>
      </div>
    </section>
  );
};

export default MailingList;
