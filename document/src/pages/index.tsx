import React from 'react';
import Link from '@docusaurus/Link';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import Layout from '@theme/Layout';

export default function Home(): React.JSX.Element {
  const {siteConfig} = useDocusaurusContext();
  return (
    <Layout title={siteConfig.title} description={siteConfig.tagline}>
      <main
        style={{
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          padding: '6rem 1rem',
          textAlign: 'center',
        }}>
        <h1>{siteConfig.title}</h1>
        <p>{siteConfig.tagline}</p>
        <div style={{marginTop: '1.5rem'}}>
          <Link className="button button--primary button--lg" to="/docs/category/api-spec">
            View API Specs
          </Link>
        </div>
      </main>
    </Layout>
  );
}
